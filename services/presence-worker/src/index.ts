// The opennet friends service on Cloudflare Workers, backed by MongoDB.
// Used by dev builds with a "Presence server URL" (docs/presence-service.md).
//
// Every /v1 call needs a Supabase access token for a SASTRA student email
// (<reg no>@sastra.ac.in); the reg no comes from that email and nothing else.
//
//   POST   /v1/me                    {"key"?: x25519 public key}   → my profile
//   PUT    /v1/me/sharing            {"on": bool}                  ghost mode off/on
//   PUT    /v1/me/spot               {"s": packed spot | null}     null: left campus, the last spot stays
//   DELETE /v1/me                    my spot (sign-out)
//   DELETE /v1/me/account            everything about me
//   GET    /v1/roster                friends + open requests (ETag / 304)
//   GET    /v1/friends[?last=1]      friends' spots, with last=1 also where they last were (ETag / 304)
//   POST   /v1/requests              {"reg": "128156078"}          send (or accept theirs)
//   POST   /v1/requests/:reg/accept
//   DELETE /v1/requests/:reg         decline theirs / cancel mine
//   PUT    /v1/friends/:reg/share    {"on": bool}                  show my spot to one friend
//   PUT    /v1/friends/:reg/card     {"card": sealed}              my reg no + DOB, sealed to their key
//   DELETE /v1/friends/:reg
//   GET    /healthz
//
// The Worker checks the token (stateless, in parallel), then hands the request
// to one Durable Object, which keeps the MongoDB connection open between
// requests and holds the per-user rate limits.

import { DurableObject } from "cloudflare:workers";
import { MongoServerError, UUID, type MongoClient } from "mongodb";

import { isUuid, verify } from "./auth";
import { DailyLimit } from "./daily";
import { QUIET_ROUTES, isQuiet } from "./quiet";
import { valid } from "./spot";
import * as store from "./store";
import { isActive, limitsFor, type SupporterDoc } from "./supporters";
import type { Collections } from "./store";

export interface Env {
  PRESENCE: DurableObjectNamespace<Presence>;
  SUPABASE_URL: string;
  PRESENCE_DB: string;
  MONGODB_URI: string;
  SUPABASE_JWT_SECRET?: string;
  /** Calls per student per UTC day (default 100). */
  DAILY_LIMIT?: string;
  /** Calls per supporter per UTC day (default 150). */
  SUPPORTER_DAILY_LIMIT?: string;
  /** Quiet hours in IST, "21-7"; "off" turns them off (src/quiet.ts). */
  QUIET_HOURS?: string;
}

const DEFAULT_DAILY_LIMIT = 100;
/** How long a supporter lookup is remembered (minutes to take effect after marking). */
const SUPPORTER_TTL_MS = 10 * 60 * 1000;
/** Calls that work even past the daily limit: sign-out and account deletion. */
const ALWAYS = new Set(["DELETE /me", "DELETE /me/account"]);

const MAX_BODY = 32 * 1024;
const WINDOW_MS = 10 * 60 * 1000;
const BUDGET = { read: 600, write: 120, ask: 30 } as const;
type Kind = keyof typeof BUDGET;
/** Headers the Worker uses to pass the checked caller to the Durable Object. */
const H = { id: "x-opennet-user", reg: "x-opennet-reg", name: "x-opennet-name", avatar: "x-opennet-avatar" };
const REG_RE = /^[0-9]{6,12}$/;
const KEY_RE = /^[A-Za-z0-9_-]{43}$/;
const CARD_RE = /^[A-Za-z0-9_-]{60,600}$/;

function json(body: unknown, status = 200, headers: Record<string, string> = {}): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json", "cache-control": "private, no-cache", ...headers },
  });
}
/** An error with a stable `code` the app maps to its own words. */
const error = (status: number, code: string, msg: string) => json({ error: msg, code }, status);
const done = () => new Response(null, { status: 204 });

function stub(env: Env) {
  return env.PRESENCE.get(env.PRESENCE.idFromName("presence"));
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const { pathname } = new URL(request.url);
    if (pathname === "/healthz") return new Response("ok");
    if (!pathname.startsWith("/v1/")) return error(404, "not_found", "not found");
    if (QUIET_ROUTES.has(`${request.method} ${pathname}`) && isQuiet(env.QUIET_HOURS, Date.now())) {
      return error(403, "quiet_hours", "friends' places are off from 9 PM to 7 AM");
    }
    const who = await verify(request, env);
    if (!who) return error(401, "signed_out", "sign in again");
    if (!who.reg) return error(403, "students_only", "only SASTRA student accounts (reg no @sastra.ac.in)");
    const headers = new Headers(request.headers);
    headers.delete("authorization"); // the Durable Object never sees the token
    headers.set(H.id, who.id);
    headers.set(H.reg, who.reg);
    headers.set(H.name, encodeURIComponent(who.name));
    if (who.avatar) headers.set(H.avatar, who.avatar);
    else headers.delete(H.avatar);
    return stub(env).fetch(new Request(request, { headers }));
  },
} satisfies ExportedHandler<Env>;

interface CachedSupporter {
  doc: SupporterDoc | null;
  exp: number;
}

interface Window {
  start: number;
  read: number;
  write: number;
  ask: number;
}

/** What the app sees of a supporter: null when none or expired. */
function supporterView(doc: SupporterDoc | null) {
  if (!doc || !isActive(doc, new Date())) return null;
  return { tier: doc.tier, until: doc.until ? doc.until.toISOString() : null };
}

async function etagged(request: Request, body: unknown): Promise<Response> {
  const text = JSON.stringify(body);
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)));
  const etag = `"${[...hash.slice(0, 8)].map((b) => b.toString(16).padStart(2, "0")).join("")}"`;
  if (request.headers.get("if-none-match") === etag) {
    return new Response(null, { status: 304, headers: { etag } });
  }
  return new Response(text, {
    headers: { "content-type": "application/json", etag, "cache-control": "private, no-cache" },
  });
}

export class Presence extends DurableObject<Env> {
  private client?: MongoClient;
  private ready?: Promise<Collections>;
  private limits = new Map<string, Window>();
  private daily?: DailyLimit;
  private supporters = new Map<string, CachedSupporter>();

  private dailyLimit(): DailyLimit {
    if (!this.daily) {
      const n = Number.parseInt(this.env.DAILY_LIMIT ?? "", 10);
      this.daily = new DailyLimit(this.ctx.storage, Number.isFinite(n) && n > 0 ? n : DEFAULT_DAILY_LIMIT);
    }
    return this.daily;
  }

  /**
   * The supporter document for a reg no (or null), remembered for 10 minutes
   * so the daily check doesn't read MongoDB on every call. If MongoDB can't
   * be reached the person gets normal limits and nothing is cached.
   */
  private async supporter(reg: string, now = Date.now()): Promise<SupporterDoc | null> {
    const hit = this.supporters.get(reg);
    if (hit && hit.exp > now) return hit.doc;
    try {
      const c = await this.db();
      const doc = await c.supporters.findOne({ _id: reg });
      if (this.supporters.size > 50_000) {
        for (const [k, v] of this.supporters) if (v.exp <= now) this.supporters.delete(k);
        if (this.supporters.size > 50_000) this.supporters.clear();
      }
      this.supporters.set(reg, { doc, exp: now + SUPPORTER_TTL_MS });
      return doc;
    } catch {
      return null;
    }
  }

  /** Friend cap and daily limit for a reg no, right now. */
  private async limitsOf(reg: string) {
    const doc = await this.supporter(reg);
    return { doc, limits: limitsFor(doc, new Date(), this.env) };
  }

  /** Saves the daily counters (scheduled by DailyLimit.take). */
  async alarm(): Promise<void> {
    await this.dailyLimit().save();
  }

  /** The collections, connecting (and creating indexes) on first use. */
  private db(): Promise<Collections> {
    if (!this.ready) {
      this.ready = store.open(this.env.MONGODB_URI, this.env.PRESENCE_DB || "opennet").then(({ client, c }) => {
        this.client = client;
        return c;
      });
      this.ready.catch(() => {
        this.ready = undefined;
        this.client = undefined;
      });
    }
    return this.ready;
  }

  private allow(user: string, kind: Kind): boolean {
    const now = Date.now();
    if (this.limits.size > 50_000) {
      for (const [k, w] of this.limits) if (now - w.start >= WINDOW_MS) this.limits.delete(k);
    }
    let w = this.limits.get(user);
    if (!w || now - w.start >= WINDOW_MS) {
      w = { start: now, read: 0, write: 0, ask: 0 };
      this.limits.set(user, w);
    }
    return ++w[kind] <= BUDGET[kind];
  }

  async fetch(request: Request): Promise<Response> {
    const id = request.headers.get(H.id);
    const reg = request.headers.get(H.reg);
    if (!id || !isUuid(id) || !reg || !REG_RE.test(reg)) return error(401, "signed_out", "sign in again");
    const me: store.Me = {
      id,
      reg,
      name: decodeURIComponent(request.headers.get(H.name) ?? ""),
      avatar: request.headers.get(H.avatar),
    };
    const { pathname } = new URL(request.url);
    const parts = pathname.split("/").filter(Boolean).slice(1); // after "v1"
    const route = `${request.method} /${parts.map((p) => (REG_RE.test(p) ? ":reg" : p)).join("/")}`;
    const target = parts.find((p) => REG_RE.test(p)) ?? "";
    const kind: Kind =
      request.method === "GET" ? "read" : route === "POST /requests" ? "ask" : "write";
    const always = ALWAYS.has(route);
    // Sign-out and deletion are never refused, so they skip the lookup.
    const { daily } = always ? { daily: undefined } : (await this.limitsOf(reg)).limits;
    const day = await this.dailyLimit().take(reg, always, daily);
    if (!day.ok) {
      return json(
        { error: "today's requests are used up", code: "daily_limit" },
        429,
        { "retry-after": String(day.reset), "x-opennet-limit": "daily", "x-opennet-remaining": "0" },
      );
    }
    if (!this.allow(id, kind)) return error(429, "slow_down", "slow down");
    const res = await this.route(route, me, target, request);
    const out = new Response(res.body, res);
    out.headers.set("x-opennet-remaining", String(day.remaining));
    return out;
  }

  private async route(
    route: string,
    me: store.Me,
    target: string,
    request: Request,
  ): Promise<Response> {
    const id = me.id;
    try {
      const c = await this.db();
      switch (route) {
        case "POST /me":
          return await this.postMe(c, me, request);
        case "PUT /me/sharing":
          return await this.putSharing(c, me, request);
        case "PUT /me/spot":
          return await this.putSpot(c, me, request);
        case "DELETE /me":
          await c.presence.deleteOne({ _id: new UUID(id) });
          return done();
        case "DELETE /me/account":
          await store.deleteAccount(c, id);
          return done();
        case "GET /roster":
          return await etagged(request, await this.rosterOf(c, me));
        case "GET /friends":
          return await etagged(request, await store.friendSpots(c, id, new URL(request.url).searchParams.get("last") === "1"));
        case "POST /requests":
          return await this.request(c, me, request);
        case "POST /requests/:reg/accept":
          return await this.accept(c, me, target);
        case "DELETE /requests/:reg":
          return await this.dropRequest(c, me, target);
        case "PUT /friends/:reg/share":
          return await this.putShare(c, me, target, request);
        case "PUT /friends/:reg/card":
          return await this.putCard(c, me, target, request);
        case "DELETE /friends/:reg":
          return await this.unfriend(c, me, target);
        case "PUT /me/viewers":
          // Viewers come from friendships on this server now.
          return error(410, "update_app", "update the app");
        default:
          return error(404, "not_found", "not found");
      }
    } catch (e) {
      // Never the URI or a token: just what kind of failure.
      console.error("opennet: store error", e instanceof Error ? e.name : "unknown");
      return error(503, "unavailable", "try again later");
    }
  }

  /** The roster plus my limits and supporter tier. */
  private async rosterOf(c: Collections, me: store.Me) {
    const [r, { doc, limits }] = await Promise.all([store.roster(c, me.id), this.limitsOf(me.reg)]);
    return {
      ...r,
      limits,
      supporter: supporterView(doc),
    };
  }

  private async body(request: Request): Promise<Record<string, unknown> | null> {
    const text = await request.text();
    if (text.length > MAX_BODY) return null;
    if (!text.trim()) return {};
    try {
      const v = JSON.parse(text);
      return v && typeof v === "object" && !Array.isArray(v) ? v : null;
    } catch {
      return null;
    }
  }

  /** My profile, created on first call. `key` is my card key (optional). */
  private async postMe(c: Collections, me: store.Me, request: Request): Promise<Response> {
    const body = await this.body(request);
    if (!body) return error(400, "bad_request", 'expected {"key"?: public key}');
    const key = body.key;
    if (key !== undefined && (typeof key !== "string" || !KEY_RE.test(key))) {
      return error(400, "bad_request", "key must be 32 bytes, base64url");
    }
    const u = await store.upsertMe(c, me, key as string | undefined);
    const { doc, limits } = await this.limitsOf(me.reg);
    return json({
      reg: u.r,
      name: u.n,
      avatar: u.a ?? null,
      sharing: u.g !== true,
      limits,
      supporter: supporterView(doc),
    });
  }

  private async putSharing(c: Collections, me: store.Me, request: Request): Promise<Response> {
    const body = await this.body(request);
    if (!body || typeof body.on !== "boolean") return error(400, "bad_request", 'expected {"on": bool}');
    const r = await c.users.updateOne(
      { _id: new UUID(me.id) },
      body.on ? { $unset: { g: "" } } : { $set: { g: true } },
    );
    if (r.matchedCount === 0) return error(409, "no_profile", "open Friends first");
    await store.refreshViewers(c, me.id, !body.on);
    return done();
  }

  private async putSpot(c: Collections, me: store.Me, request: Request): Promise<Response> {
    const body = await this.body(request);
    // `s` must be present: a missing field must not read as "ghost".
    if (!body || !("s" in body)) return error(400, "bad_request", 'expected {"s": packed spot or null}');
    const s = body.s;
    if (s !== null && !valid(s)) return error(400, "bad_request", "s is not a valid packed grid spot");
    await store.setSpot(c, me.id, s === null ? null : Math.trunc(s as number));
    return done();
  }

  /** The other student by reg no, and our link if any. */
  private async other(c: Collections, me: store.Me, reg: string) {
    if (!REG_RE.test(reg)) return error(400, "bad_request", "not a register number");
    if (reg === me.reg) return error(400, "own", "that's you");
    const them = await store.findByReg(c, reg);
    if (!them) return error(404, "not_on_opennet", "not on opennet yet");
    const theirId = store.uuidString(them._id);
    const p = store.pair(me.id, theirId);
    const link = await c.links.findOne({ _id: p.id });
    return { them, theirId, p, link } as const;
  }

  private async hasProfile(c: Collections, id: string) {
    return (await c.users.countDocuments({ _id: new UUID(id) }, { limit: 1 })) > 0;
  }

  /** Sends a request; if they had already asked me, we become friends. */
  private async request(c: Collections, me: store.Me, request: Request): Promise<Response> {
    const body = await this.body(request);
    const reg = typeof body?.reg === "string" ? body.reg.trim() : "";
    if (!(await this.hasProfile(c, me.id))) return error(409, "no_profile", "open Friends first");
    const o = await this.other(c, me, reg);
    if (o instanceof Response) return o;
    const { them, theirId, p, link } = o;
    const out = (status: string) => json({ status, reg: them.r, name: them.n });
    if (link?.f) return out("friends");
    if (link && store.uuidString(link.by) === me.id) return out("requested");
    if (link) return (await this.befriend(c, me, theirId, them.r, link._id)) ?? out("friends");
    const open = await c.links.countDocuments({ u: new UUID(me.id), f: false, by: new UUID(me.id) });
    if (open >= store.MAX_OUTGOING) return error(429, "too_many_requests", "too many open requests");
    try {
      await c.links.insertOne({
        _id: p.id,
        u: p.u,
        f: false,
        by: new UUID(me.id),
        zl: true,
        zh: true,
        t: new Date(),
      });
    } catch (e) {
      // They asked me at the same moment: accept theirs.
      if (e instanceof MongoServerError && e.code === 11000) {
        return (await this.befriend(c, me, theirId, them.r, p.id)) ?? out("friends");
      }
      throw e;
    }
    return out("requested");
  }

  /** Turns a request into a friendship. A Response only when refused. */
  private async befriend(
    c: Collections,
    me: store.Me,
    theirId: string,
    theirReg: string,
    linkId: string,
  ): Promise<Response | undefined> {
    // Each side is held to its own cap (supporters have more).
    const [mine, theirs, myCap, theirCap] = await Promise.all([
      c.links.countDocuments({ u: new UUID(me.id), f: true }),
      c.links.countDocuments({ u: new UUID(theirId), f: true }),
      this.limitsOf(me.reg).then((x) => x.limits.friends),
      this.limitsOf(theirReg).then((x) => x.limits.friends),
    ]);
    if (mine >= myCap || theirs >= theirCap) {
      // `limit` is the caller's cap; `by` says whose list is full.
      return json(
        { error: `at most ${myCap} friends`, code: "friend_limit", limit: myCap, by: mine >= myCap ? "me" : "them" },
        409,
      );
    }
    await c.links.updateOne({ _id: linkId, f: false }, { $set: { f: true, zl: true, zh: true, t: new Date() } });
    await Promise.all([store.refreshViewers(c, me.id), store.refreshViewers(c, theirId)]);
  }

  private async accept(c: Collections, me: store.Me, reg: string): Promise<Response> {
    const o = await this.other(c, me, reg);
    if (o instanceof Response) return o;
    const { them, theirId, link } = o;
    if (link?.f) return json({ status: "friends", reg: them.r, name: them.n });
    if (!link || store.uuidString(link.by) === me.id) return error(404, "no_request", "no request from them");
    return (await this.befriend(c, me, theirId, them.r, link._id)) ?? json({ status: "friends", reg: them.r, name: them.n });
  }

  private async dropRequest(c: Collections, me: store.Me, reg: string): Promise<Response> {
    const o = await this.other(c, me, reg);
    if (o instanceof Response) return o;
    await c.links.deleteOne({ _id: o.p.id, f: false });
    return done();
  }

  private async friendLink(c: Collections, me: store.Me, reg: string) {
    const o = await this.other(c, me, reg);
    if (o instanceof Response) return o;
    if (!o.link?.f) return error(404, "not_friends", "not friends");
    return { ...o, link: o.link, s: store.side(o.link, me.id) } as const;
  }

  private async putShare(c: Collections, me: store.Me, reg: string, request: Request): Promise<Response> {
    const body = await this.body(request);
    if (!body || typeof body.on !== "boolean") return error(400, "bad_request", 'expected {"on": bool}');
    const o = await this.friendLink(c, me, reg);
    if (o instanceof Response) return o;
    await c.links.updateOne({ _id: o.link._id }, { $set: { [o.s.myShareField]: body.on } });
    await store.refreshViewers(c, me.id);
    return done();
  }

  /** My card for a friend. The server can't open it: it is sealed to their key. */
  private async putCard(c: Collections, me: store.Me, reg: string, request: Request): Promise<Response> {
    const body = await this.body(request);
    const card = body?.card;
    if (typeof card !== "string" || !CARD_RE.test(card)) return error(400, "bad_request", 'expected {"card": sealed}');
    const o = await this.friendLink(c, me, reg);
    if (o instanceof Response) return o;
    await c.links.updateOne({ _id: o.link._id }, { $set: { [o.s.myCardField]: card } });
    return done();
  }

  private async unfriend(c: Collections, me: store.Me, reg: string): Promise<Response> {
    const o = await this.other(c, me, reg);
    if (o instanceof Response) return o;
    const r = await c.links.deleteOne({ _id: o.p.id });
    if (r.deletedCount) await Promise.all([store.refreshViewers(c, me.id), store.refreshViewers(c, o.theirId)]);
    return done();
  }
}
