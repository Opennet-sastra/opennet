// Supabase access tokens, checked in the Worker without calling Supabase:
// the signature (the project's JWKS, cached per isolate; or the legacy HS256
// secret), `exp`, `aud = authenticated` and the issuer. `sub` is the only
// user id trusted, and the token's `email` is the only source of the reg no.
// Tokens are never logged.

import { createRemoteJWKSet, decodeProtectedHeader, jwtVerify, type JWTPayload, type JWTVerifyGetKey } from "jose";

export interface AuthEnv {
  SUPABASE_URL: string;
  SUPABASE_JWT_SECRET?: string;
}

const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/**
 * A SASTRA student's email: the register number, then `@sastra.ac.in`.
 * Faculty addresses carry a name instead of digits and are refused.
 */
const STUDENT_EMAIL_RE = /^([0-9]{6,12})@sastra\.ac\.in$/i;

let jwks: { url: string; get: JWTVerifyGetKey } | undefined;

function keySet(issuer: string): JWTVerifyGetKey {
  const url = `${issuer}/.well-known/jwks.json`;
  if (jwks?.url !== url) {
    // Unknown `kid` (Supabase rotated keys): one fresh download, at most once a minute.
    jwks = { url, get: createRemoteJWKSet(new URL(url), { cooldownDuration: 60_000, cacheMaxAge: 600_000 }) };
  }
  return jwks.get;
}

/** Who a valid token belongs to. */
export interface Caller {
  /** Supabase user id, lower case. */
  id: string;
  /** Register number from a student email, else null (not a student). */
  reg: string | null;
  /** Google name and picture from the token's user metadata ("" / null if none). */
  name: string;
  avatar: string | null;
}

/** The register number in a SASTRA student email, else null. */
export function studentReg(email: unknown): string | null {
  if (typeof email !== "string") return null;
  const m = STUDENT_EMAIL_RE.exec(email.trim());
  return m ? m[1] : null;
}

function text(v: unknown, max: number): string {
  return typeof v === "string" ? v.replace(/[\u0000-\u001f\u007f]/g, "").trim().slice(0, max) : "";
}

function caller(payload: JWTPayload): Caller | null {
  const sub = payload.sub;
  if (typeof sub !== "string" || !UUID_RE.test(sub)) return null;
  const meta = (payload.user_metadata ?? {}) as Record<string, unknown>;
  const avatar = text(meta.avatar_url ?? meta.picture, 500);
  return {
    id: sub.toLowerCase(),
    reg: studentReg(payload.email),
    name: text(meta.full_name ?? meta.name, 80),
    avatar: avatar.startsWith("https://") ? avatar : null,
  };
}

/** The caller of a valid `Authorization: Bearer …` header, else null. */
export async function verify(request: Request, env: AuthEnv): Promise<Caller | null> {
  const header = request.headers.get("authorization") ?? "";
  if (!header.startsWith("Bearer ")) return null;
  const token = header.slice(7).trim();
  if (!token) return null;
  const issuer = `${env.SUPABASE_URL.replace(/\/+$/, "")}/auth/v1`;
  const common = { issuer, audience: "authenticated", clockTolerance: 30 };
  try {
    const { alg } = decodeProtectedHeader(token);
    const { payload } =
      alg === "HS256"
        ? env.SUPABASE_JWT_SECRET
          ? await jwtVerify(token, new TextEncoder().encode(env.SUPABASE_JWT_SECRET), { ...common, algorithms: ["HS256"] })
          : { payload: null }
        : await jwtVerify(token, keySet(issuer), { ...common, algorithms: ["ES256", "RS256", "EdDSA"] });
    return payload ? caller(payload) : null;
  } catch {
    return null;
  }
}

export function isUuid(s: unknown): s is string {
  return typeof s === "string" && UUID_RE.test(s);
}
