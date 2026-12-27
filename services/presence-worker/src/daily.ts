// Daily request limit per student (per Google account, i.e. per reg no).
//
// Every app call that reaches the Durable Object counts. The day is the UTC
// day, so it resets at 00:00 UTC (05:30 IST), together with Cloudflare's own
// 100,000-requests-a-day count on the free plan.
//
// Counters live in memory and are saved to Durable Object storage at most
// once a minute, in 16 shards by reg no, writing only the shards that
// changed. Storage writes are capped too (100,000 rows a day on the free
// plan): this costs at most 16 × 1,440 = 23,040 a day. If the object is
// evicted before a save, up to a minute of counts is lost, which only errs
// in the student's favour.

export const SHARDS = 16;
const SAVE_MS = 60_000;

export interface Verdict {
  ok: boolean;
  /** Calls left today after this one (0 when refused). */
  remaining: number;
  /** Seconds until the next UTC midnight. */
  reset: number;
}

type Counts = Map<string, number>;

export function utcDay(now: number): string {
  return new Date(now).toISOString().slice(0, 10);
}

export function secondsToReset(now: number): number {
  const d = new Date(now);
  const next = Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate() + 1);
  return Math.max(1, Math.ceil((next - now) / 1000));
}

export function shardOf(reg: string): number {
  let h = 0;
  for (let i = 0; i < reg.length; i++) h = (h * 31 + reg.charCodeAt(i)) >>> 0;
  return h % SHARDS;
}

const key = (day: string, shard: number) => `daily:${day}:${shard}`;

export class DailyLimit {
  private day = "";
  private counts: Counts = new Map();
  private dirty = new Set<number>();
  private loading?: Promise<void>;

  constructor(
    private readonly storage: DurableObjectStorage,
    private readonly defaultLimit: number,
  ) {}

  /** Loads today's saved counters, once per day per object. */
  private async load(day: string): Promise<void> {
    if (this.day === day) return;
    if (!this.loading) {
      this.loading = (async () => {
        const saved = await this.storage.get<Record<string, number>>(
          Array.from({ length: SHARDS }, (_, i) => key(day, i)),
        );
        const counts: Counts = new Map();
        for (const shard of saved.values()) {
          for (const [reg, n] of Object.entries(shard)) counts.set(reg, n);
        }
        this.day = day;
        this.counts = counts;
        this.dirty.clear();
        // Yesterday's shards are no longer needed.
        const old = await this.storage.list({ prefix: "daily:" });
        const stale = [...old.keys()].filter((k) => !k.startsWith(`daily:${day}:`));
        if (stale.length) await this.storage.delete(stale);
      })().finally(() => {
        this.loading = undefined;
      });
    }
    await this.loading;
  }

  /**
   * Counts one call by `reg`. `always` calls (sign-out, account deletion)
   * are counted but never refused. `limit` is this person's daily limit
   * (supporters have a higher one); the constructor's is the default.
   */
  async take(reg: string, always = false, limit = this.defaultLimit, now = Date.now()): Promise<Verdict> {
    await this.load(utcDay(now));
    const reset = secondsToReset(now);
    const used = this.counts.get(reg) ?? 0;
    if (used >= limit && !always) return { ok: false, remaining: 0, reset };
    this.counts.set(reg, used + 1);
    this.dirty.add(shardOf(reg));
    await this.schedule();
    return { ok: true, remaining: Math.max(0, limit - used - 1), reset };
  }

  /** Calls used today by `reg` (for tests and logs). */
  used(reg: string): number {
    return this.counts.get(reg) ?? 0;
  }

  private async schedule(): Promise<void> {
    if ((await this.storage.getAlarm()) === null) await this.storage.setAlarm(Date.now() + SAVE_MS);
  }

  /** Writes the changed shards; called from the Durable Object's alarm. */
  async save(): Promise<void> {
    if (!this.dirty.size || !this.day) return;
    const shards: Record<string, Record<string, number>> = {};
    for (const s of this.dirty) shards[key(this.day, s)] = {};
    for (const [reg, n] of this.counts) {
      const k = key(this.day, shardOf(reg));
      if (k in shards) shards[k][reg] = n;
    }
    this.dirty.clear();
    await this.storage.put(shards);
  }
}
