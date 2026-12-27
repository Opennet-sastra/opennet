// Every MongoDB call of the service, and the rules that keep the three
// collections in step. Layout and reasons: services/presence-worker/README.md.
//
//   users     { _id: UUID, r: "128156078", n, a?, k?, g?, c, t }
//   links     { _id: "<lo>|<hi>", u: [lo, hi], f, by, cl?, ch?, zl, zh, t }
//   presence  { _id: UUID, s?, t, v: [UUID], g?, o? }
//
// A link is one pair of students: a request (`f: false`, sent by `by`) or a
// friendship (`f: true`). `lo`/`hi` are the two user ids in sorted order;
// the fields ending in `l` belong to `lo`, in `h` to `hi`:
//   cl: lo's sealed card (reg no + DOB) for hi; ch: hi's for lo
//   zl: lo shows hi their spot;                  zh: hi shows lo theirs
// `presence.v` (who may see my spot) is derived from links and kept by
// `refreshViewers`, so a phone can never widen it.

import { MongoClient, MongoServerError, UUID, type Collection, type Db } from "mongodb";

import type { SupporterDoc } from "./supporters";

/** Someone counts as "there now" for this long after their last write. */
export const FRESH_S = 30 * 60;
/** After that their last spot is kept this long, then MongoDB deletes it. */
export const KEEP_S = 24 * 60 * 60;
/** Open requests one student may have sent at once. */
export const MAX_OUTGOING = 50;
/** Default friend cap; supporters get more (supporters.ts `limitsFor`). */
export const MAX_FRIENDS = 5;

export interface UserDoc {
  _id: UUID;
  /** Register number, from the student email: never from a request body. */
  r: string;
  n: string;
  a?: string;
  /** X25519 public key (base64url) friends seal their cards to. */
  k?: string;
  /** Ghost mode: no friend sees my spot. */
  g?: boolean;
  c: Date;
  t: Date;
}

export interface LinkDoc {
  _id: string;
  u: [UUID, UUID];
  f: boolean;
  by: UUID;
  cl?: string;
  ch?: string;
  zl: boolean;
  zh: boolean;
  t: Date;
}

export interface PresenceDoc {
  _id: UUID;
  s?: number;
  /** When I was at `s`. */
  t: Date;
  v: UUID[];
  g?: boolean;
  /** When I left campus; gone with the next spot. */
  o?: Date;
}

export interface Collections {
  users: Collection<UserDoc>;
  links: Collection<LinkDoc>;
  presence: Collection<PresenceDoc>;
  /** Paid supporters by reg no; written only by scripts/supporter.mjs. */
  supporters: Collection<SupporterDoc>;
}

export async function open(uri: string, db: string): Promise<{ client: MongoClient; c: Collections }> {
  const client = new MongoClient(uri, {
    maxPoolSize: 2,
    minPoolSize: 0,
    maxIdleTimeMS: 20_000,
    serverSelectionTimeoutMS: 5_000,
  });
  await client.connect();
  const d: Db = client.db(db);
  const c: Collections = {
    users: d.collection<UserDoc>("users"),
    links: d.collection<LinkDoc>("links"),
    presence: d.collection<PresenceDoc>("presence"),
    supporters: d.collection<SupporterDoc>("supporters"),
  };
  await Promise.all([
    expireSpots(d, c),
    c.presence.createIndex({ v: 1 }),
    c.users.createIndex({ r: 1 }, { unique: true }),
    c.links.createIndex({ u: 1 }),
  ]);
  return { client, c };
}

/** The TTL index on `t`; one made with another lifetime is changed in place. */
async function expireSpots(d: Db, c: Collections): Promise<void> {
  try {
    await c.presence.createIndex({ t: 1 }, { expireAfterSeconds: KEEP_S });
  } catch (e) {
    // 85: IndexOptionsConflict, the index has the old `expireAfterSeconds`.
    if (!(e instanceof MongoServerError && e.code === 85)) throw e;
    // If that is refused, spots just go sooner: no reason to stop the service.
    await d
      .command({ collMod: "presence", index: { keyPattern: { t: 1 }, expireAfterSeconds: KEEP_S } })
      .catch((e2) => console.error("opennet: spot lifetime not changed", e2 instanceof Error ? e2.name : "unknown"));
  }
}

/** A binary UUID from MongoDB as `xxxxxxxx-xxxx-…`, or "" if it isn't one. */
export function uuidString(v: unknown): string {
  try {
    const b = v as { toUUID?: () => UUID; toHexString?: (dashes: boolean) => string };
    if (b instanceof UUID) return b.toHexString(true).toLowerCase();
    return b.toUUID ? b.toUUID().toHexString(true).toLowerCase() : "";
  } catch {
    return "";
  }
}

/** The pair key and which side `me` is on. */
export function pair(me: string, other: string): { id: string; u: [UUID, UUID]; meLo: boolean } {
  const meLo = me < other;
  const [lo, hi] = meLo ? [me, other] : [other, me];
  return { id: `${lo}|${hi}`, u: [new UUID(lo), new UUID(hi)], meLo };
}

/** The other student in a link, seen from `me`. */
export function side(link: LinkDoc, me: string) {
  const lo = uuidString(link.u[0]);
  const meLo = lo === me;
  return {
    other: meLo ? uuidString(link.u[1]) : lo,
    /** I show them my spot. */
    iShare: meLo ? link.zl : link.zh,
    /** They show me their spot. */
    theyShare: meLo ? link.zh : link.zl,
    /** Their sealed card for me. */
    theirCard: meLo ? link.ch : link.cl,
    /** My sealed card for them (I sent one). */
    myCard: meLo ? link.cl : link.ch,
    /** The request is from me. */
    fromMe: uuidString(link.by) === me,
    myShareField: meLo ? "zl" : "zh",
    myCardField: meLo ? "cl" : "ch",
    theirCardField: meLo ? "ch" : "cl",
  } as const;
}

// ── Profiles ─────────────────────────────────────────────────────────────────

export interface Me {
  id: string;
  reg: string;
  name: string;
  avatar: string | null;
}

/**
 * Creates or refreshes my profile from the token (name, picture, reg no) and
 * my card key. The reg no is unique: if another user id holds it, that is an
 * old account for the same email (deleted and signed up again), and it goes.
 */
export async function upsertMe(c: Collections, me: Me, key: string | undefined): Promise<UserDoc> {
  const _id = new UUID(me.id);
  const now = new Date();
  const set: Partial<UserDoc> = { r: me.reg, n: me.name || me.reg, t: now };
  if (me.avatar) set.a = me.avatar;
  if (key) set.k = key;
  const before = await (async () => {
    try {
      return await c.users.findOneAndUpdate(
        { _id },
        { $set: set, $setOnInsert: { c: now } },
        { upsert: true, returnDocument: "before" },
      );
    } catch (e) {
      if (!(e instanceof MongoServerError && e.code === 11000)) throw e;
      const stale = await c.users.findOne({ r: me.reg, _id: { $ne: _id } }, { projection: { _id: 1 } });
      if (stale) await deleteAccount(c, uuidString(stale._id));
      return c.users.findOneAndUpdate(
        { _id },
        { $set: set, $setOnInsert: { c: now } },
        { upsert: true, returnDocument: "before" },
      );
    }
  })();
  // A new key (reinstall, new phone): cards sealed to the old one can't be
  // opened any more. Drop them, so friends' phones seal new ones.
  if (key && before?.k && before.k !== key) {
    await c.links.bulkWrite(
      [
        { updateMany: { filter: { "u.0": _id }, update: { $unset: { ch: "" } } } },
        { updateMany: { filter: { "u.1": _id }, update: { $unset: { cl: "" } } } },
      ],
      { ordered: false },
    );
  }
  return { _id, c: before?.c ?? now, ...before, ...set } as UserDoc;
}

export function findByReg(c: Collections, reg: string) {
  return c.users.findOne({ r: reg });
}

/** Deletes everything about a student: profile, links, spot. */
export async function deleteAccount(c: Collections, id: string): Promise<void> {
  const _id = new UUID(id);
  const links = await c.links.find({ u: _id, f: true }, { projection: { u: 1 } }).toArray();
  await Promise.all([
    c.users.deleteOne({ _id }),
    c.links.deleteMany({ u: _id }),
    c.presence.deleteOne({ _id }),
  ]);
  const friends = links.map((l) => side(l as LinkDoc, id).other).filter(Boolean);
  await Promise.all(friends.map((f) => refreshViewers(c, f)));
}

// ── Viewers ──────────────────────────────────────────────────────────────────

/** Who may see `id`'s spot: friends they share with. */
export async function viewersOf(c: Collections, id: string): Promise<UUID[]> {
  const links = await c.links
    .find({ u: new UUID(id), f: true }, { projection: { u: 1, zl: 1, zh: 1, by: 1, f: 1 } })
    .toArray();
  return links
    .map((l) => side(l as LinkDoc, id))
    .filter((s) => s.iShare && s.other)
    .map((s) => new UUID(s.other))
    .sort((a, b) => (uuidString(a) < uuidString(b) ? -1 : 1));
}

/**
 * Rewrites `id`'s viewers (and ghost flag) on their live spot, if they have
 * one. Called after anything that changes who may see them. Without a live
 * spot nothing is written: the next spot write builds the list.
 */
export async function refreshViewers(c: Collections, id: string, ghost?: boolean): Promise<void> {
  const _id = new UUID(id);
  const g = ghost ?? (await c.users.findOne({ _id }, { projection: { g: 1 } }))?.g === true;
  const v = await viewersOf(c, id);
  await c.presence.updateOne(
    { _id },
    g ? { $set: { v, g: true }, $unset: { s: "", o: "" } } : { $set: { v }, $unset: { g: "" } },
  );
}

/**
 * Writes my spot. `null`: I left campus; my last spot stays, with the time I
 * was there (`t`), marked as left (`o`). The usual case is one write; only
 * the first spot after the document expired, or one sent while in ghost mode,
 * reads profile and links to rebuild the document.
 */
export async function setSpot(c: Collections, id: string, s: number | null): Promise<void> {
  const _id = new UUID(id);
  const now = new Date();
  const fast =
    s === null
      ? await c.presence.updateOne({ _id }, { $set: { o: now } })
      : await c.presence.updateOne({ _id, g: { $exists: false } }, { $set: { s, t: now }, $unset: { o: "" } });
  if (fast.matchedCount > 0) return;
  const [user, v] = await Promise.all([c.users.findOne({ _id }, { projection: { g: 1 } }), viewersOf(c, id)]);
  const ghost = !user || user.g === true;
  // `t` is always set: MongoDB never expires a document without it.
  const doc: Partial<PresenceDoc> = { t: now, v };
  const unset: Record<string, ""> = {};
  if (s !== null && !ghost) doc.s = s;
  else unset.s = "";
  if (s === null) doc.o = now;
  else unset.o = "";
  if (ghost) doc.g = true;
  else unset.g = "";
  await c.presence.updateOne({ _id }, { $set: doc, ...(Object.keys(unset).length ? { $unset: unset } : {}) }, { upsert: true });
}

export interface FriendSpot {
  i: string;
  /** Where they are now. */
  s?: number;
  /** Where they last were (only when asked for with `?last=1`). */
  p?: number;
  /** Unix seconds: when they were there. */
  t: number;
}

/**
 * What friends who list me as a viewer show me. There now: `s`. Otherwise
 * `last` adds the last spot as `p`; without it (apps up to 1.5.0, which would
 * draw it as live) such friends come without a spot for 30 minutes, then not
 * at all.
 */
export async function friendSpots(c: Collections, id: string, last = false): Promise<FriendSpot[]> {
  const cutoff = Date.now() - FRESH_S * 1000;
  const docs = await c.presence.find({ v: new UUID(id) }, { projection: { s: 1, t: 1, o: 1, g: 1 } }).toArray();
  const out: FriendSpot[] = [];
  for (const d of docs) {
    const i = uuidString(d._id);
    if (!i) continue;
    const f: FriendSpot = { i, t: Math.floor(d.t.getTime() / 1000) };
    const has = typeof d.s === "number" && !d.g;
    const seen = Math.max(d.t.getTime(), d.o?.getTime() ?? 0);
    if (has && !d.o && d.t.getTime() > cutoff) f.s = d.s;
    else if (last && has) f.p = d.s;
    else if (last ? !d.g : seen <= cutoff) continue;
    else if (!last && d.o) f.t = Math.floor(seen / 1000);
    out.push(f);
  }
  return out.sort((a, b) => (a.i < b.i ? -1 : a.i > b.i ? 1 : 0));
}

// ── Roster ───────────────────────────────────────────────────────────────────

export interface RosterPerson {
  i: string;
  reg: string;
  name: string;
  avatar?: string;
  /** Unix seconds: when the request was sent or the friendship began. */
  at: number;
}

export interface RosterFriend extends RosterPerson {
  /** I show them my spot. */
  share: boolean;
  /** They hide their spot from me (per friend, or ghost mode). */
  ghost: boolean;
  /** Their sealed card for me: reg no + DOB, opened only by my phone. */
  card?: string;
  /** Their card key, when they still need a card from me. */
  needs_card?: string;
}

export interface Roster {
  /** My friend cap and daily request limit (supporters get more). */
  limits?: { friends: number; daily: number };
  /** My supporter tier, or null. */
  supporter?: { tier: string; until: string | null } | null;
  friends: RosterFriend[];
  incoming: RosterPerson[];
  outgoing: RosterPerson[];
}

/** Friends and open requests in two reads. */
export async function roster(c: Collections, id: string): Promise<Roster> {
  const links = await c.links.find({ u: new UUID(id) }).toArray();
  const sides = links.map((l) => ({ l, s: side(l, id) })).filter((x) => x.s.other);
  const others = sides.map((x) => new UUID(x.s.other));
  const users = others.length
    ? await c.users.find({ _id: { $in: others } }, { projection: { r: 1, n: 1, a: 1, k: 1, g: 1 } }).toArray()
    : [];
  const byId = new Map(users.map((u) => [uuidString(u._id), u]));
  const out: Roster = { friends: [], incoming: [], outgoing: [] };
  for (const { l, s } of sides) {
    const u = byId.get(s.other);
    if (!u) continue; // account deleted mid-way
    const person: RosterPerson = { i: s.other, reg: u.r, name: u.n, at: Math.floor(l.t.getTime() / 1000) };
    if (u.a) person.avatar = u.a;
    if (!l.f) {
      (s.fromMe ? out.outgoing : out.incoming).push(person);
      continue;
    }
    const f: RosterFriend = { ...person, share: s.iShare, ghost: !s.theyShare || u.g === true };
    if (s.theirCard) f.card = s.theirCard;
    if (!s.myCard && u.k) f.needs_card = u.k;
    out.friends.push(f);
  }
  const byName = (a: RosterPerson, b: RosterPerson) => a.name.localeCompare(b.name) || a.reg.localeCompare(b.reg);
  out.friends.sort(byName);
  out.incoming.sort((a, b) => b.at - a.at);
  out.outgoing.sort((a, b) => b.at - a.at);
  return out;
}
