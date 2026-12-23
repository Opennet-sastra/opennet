// Quiet hours: friends' places (sending a spot, reading friends' spots) are
// off at night to save the daily request allowance. `spec` is "FROM-TO" in
// IST hours (UTC+5:30), e.g. "21-7" for 21:00 to 07:00; "off" or "" turns
// them off. Checked in the Worker before the token, so a refusal costs no
// Durable Object request.

const IST_OFFSET_MS = (5 * 60 + 30) * 60 * 1000;

export const QUIET_ROUTES = new Set(["PUT /v1/me/spot", "GET /v1/friends"]);

/** [from, to] hours, or null when off or malformed. */
export function parseQuiet(spec: string | undefined): [number, number] | null {
  const m = /^\s*(\d{1,2})\s*-\s*(\d{1,2})\s*$/.exec(spec ?? "");
  if (!m) return null;
  const [from, to] = [Number(m[1]), Number(m[2])];
  if (from > 23 || to > 24 || from === to) return null;
  return [from, to];
}

export function isQuiet(spec: string | undefined, now: number): boolean {
  const q = parseQuiet(spec);
  if (!q) return false;
  const hour = new Date(now + IST_OFFSET_MS).getUTCHours();
  const [from, to] = q;
  return from < to ? hour >= from && hour < to : hour >= from || hour < to;
}
