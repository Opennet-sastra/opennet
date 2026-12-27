// Supporters: students who paid by UPI and were marked by the owner with
// scripts/supporter.mjs. They get a higher friend cap and daily request limit.
// Pure helpers only; the collection itself is opened in store.ts.

export type Tier = "semester" | "lifetime" | "patron";

export interface Payment {
  amount: number;
  at: Date;
  ref?: string;
}

/** `supporters` collection document, keyed by register number. */
export interface SupporterDoc {
  _id: string;
  /** Rupees paid so far, all payments added up. */
  total: number;
  tier: Tier;
  /** End of the last supported moment (semester tier); null = forever. */
  until: Date | null;
  /** Last update. */
  at: Date;
  payments: Payment[];
}

export const DEFAULT_FRIENDS = 5;
export const SUPPORTER_FRIENDS = 10;
export const DEFAULT_DAILY = 100;
export const DEFAULT_SUPPORTER_DAILY = 150;
/** A payment this close to a semester's end runs to the end of the next one. */
export const NEXT_SEMESTER_WITHIN_DAYS = 45;

const IST_OFFSET_MS = (5 * 60 + 30) * 60 * 1000;
const DAY_MS = 86_400_000;

/** Tier for the total rupees paid; null below ₹10. */
export function tierFor(total: number): Tier | null {
  if (!Number.isFinite(total) || total < 10) return null;
  if (total < 100) return "semester";
  if (total < 500) return "lifetime";
  return "patron";
}

/** Last instant (23:59:59.999 IST) of the calendar day y-m-d (m is 0-based). */
function endOfDayIst(y: number, m: number, d: number): Date {
  return new Date(Date.UTC(y, m, d + 1) - IST_OFFSET_MS - 1);
}

/**
 * Until when a semester payment marked at `now` counts. Semesters end on
 * 30 June and 31 December (end of day IST). Marked within 45 days of that
 * end (45 days left or fewer, counting today), it runs to the end of the
 * following semester instead.
 */
export function semesterEnd(now: Date): Date {
  const ist = new Date(now.getTime() + IST_OFFSET_MS);
  const y = ist.getUTCFullYear();
  const today = Date.UTC(y, ist.getUTCMonth(), ist.getUTCDate());
  const june = ist.getUTCMonth() <= 5;
  const [em, ed] = june ? [5, 30] : [11, 31];
  const daysLeft = Math.round((Date.UTC(y, em, ed) - today) / DAY_MS);
  if (daysLeft > NEXT_SEMESTER_WITHIN_DAYS) return endOfDayIst(y, em, ed);
  return june ? endOfDayIst(y, 11, 31) : endOfDayIst(y + 1, 5, 30);
}

/** Is this person a supporter right now? */
export function isActive(doc: Pick<SupporterDoc, "until"> | null | undefined, now: Date): boolean {
  if (!doc) return false;
  return doc.until === null || doc.until.getTime() >= now.getTime();
}

export interface LimitEnv {
  DAILY_LIMIT?: string;
  SUPPORTER_DAILY_LIMIT?: string;
}

function positive(v: string | undefined, fallback: number): number {
  const n = Number.parseInt(v ?? "", 10);
  return Number.isFinite(n) && n > 0 ? n : fallback;
}

/** Friend cap and daily request limit for a person with this (maybe no) doc. */
export function limitsFor(
  doc: Pick<SupporterDoc, "until"> | null | undefined,
  now: Date,
  env: LimitEnv,
): { friends: number; daily: number } {
  if (isActive(doc, now)) {
    return { friends: SUPPORTER_FRIENDS, daily: positive(env.SUPPORTER_DAILY_LIMIT, DEFAULT_SUPPORTER_DAILY) };
  }
  return { friends: DEFAULT_FRIENDS, daily: positive(env.DAILY_LIMIT, DEFAULT_DAILY) };
}
