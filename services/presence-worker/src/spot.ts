// A grid spot packed into one 32-bit integer. Same layout as
// services/presence/src/spot.rs and the app's presence_server.rs:
//
//   bit 31   30..28        27..16   15..4    3..0
//       0    grid version  col      row      sub = dx * 3 + dy
//
// Example: g30:41:17:21 -> (41 << 16) | (17 << 4) | 7 = 2687255.

export const GRID_V0 = 0;

export function pack(version: number, col: number, row: number, dx: number, dy: number): number | null {
  const ok = (v: number, max: number) => Number.isInteger(v) && v >= 0 && v <= max;
  if (!ok(version, 7) || !ok(col, 0xfff) || !ok(row, 0xfff) || !ok(dx, 2) || !ok(dy, 2)) return null;
  const v = version * 2 ** 28 + col * 2 ** 16 + row * 2 ** 4 + dx * 3 + dy;
  return v <= 0x7fffffff ? v : null;
}

export function unpack(s: number): [number, number, number, number, number] | null {
  if (!Number.isInteger(s) || s < 0 || s > 0x7fffffff) return null;
  const sub = s & 0xf;
  if (sub > 8) return null;
  return [s >>> 28, (s >>> 16) & 0xfff, (s >>> 4) & 0xfff, Math.floor(sub / 3), sub % 3];
}

/** True for a spot with a grid version this service knows. */
export function valid(s: unknown): s is number {
  if (typeof s !== "number") return false;
  const u = unpack(s);
  return u !== null && u[0] === GRID_V0;
}
