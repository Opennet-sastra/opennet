// Owner's tool: mark students as supporters after seeing their UPI payment.
//
//   MONGODB_URI=... npm run supporter -- add <reg> <amount> [--ref <upi-txn-id>] [--until YYYY-MM-DD] [--db <name>]
//   MONGODB_URI=... npm run supporter -- list [--db <name>]
//   MONGODB_URI=... npm run supporter -- remove <reg> [--db <name>]
//
// Writes the `supporters` collection the Worker reads (src/supporters.ts).
// The Worker remembers a lookup for up to 10 minutes, so a change shows then.
import { MongoClient } from "mongodb";
import { isActive, semesterEnd, tierFor } from "../src/supporters.ts";

const REG_RE = /^[0-9]{6,12}$/; // same as src/index.ts
const DEFAULT_DB = "opennet"; // wrangler.jsonc PRESENCE_DB

function die(msg) {
  console.error(msg);
  process.exit(1);
}

const USAGE = `usage (MONGODB_URI in the environment):
  add <reg> <amount> [--ref <upi-txn-id>] [--until YYYY-MM-DD] [--db <name>]
  list [--db <name>]
  remove <reg> [--db <name>]`;

const args = process.argv.slice(2);
const flags = {};
const pos = [];
for (let i = 0; i < args.length; i++) {
  if (args[i].startsWith("--")) {
    const v = args[++i];
    if (v === undefined || v.startsWith("--")) die(`${args[i - 1]} needs a value\n${USAGE}`);
    flags[args[i - 1].slice(2)] = v;
  } else pos.push(args[i]);
}
const [cmd, reg, amountArg] = pos;

const uri = process.env.MONGODB_URI;
if (!uri) die("set MONGODB_URI");
if (!["add", "list", "remove"].includes(cmd)) die(USAGE);
for (const f of Object.keys(flags)) if (!["ref", "until", "db"].includes(f)) die(`unknown option --${f}\n${USAGE}`);
if (cmd !== "list" && !REG_RE.test(reg ?? "")) die("reg must be 6-12 digits");

let amount, until;
if (cmd === "add") {
  if (!/^[0-9]+$/.test(amountArg ?? "") || Number(amountArg) <= 0) die("amount must be a positive whole number of rupees");
  amount = Number(amountArg);
  if (flags.until !== undefined) {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(flags.until)) die("--until must be YYYY-MM-DD");
    const [y, m, d] = flags.until.split("-").map(Number);
    const t = new Date(Date.UTC(y, m - 1, d + 1) - (5 * 60 + 30) * 60_000 - 1); // end of that day, IST
    if (new Date(Date.UTC(y, m - 1, d)).toISOString().slice(0, 10) !== flags.until) die("--until is not a real date");
    until = t;
  }
}

const show = (d, now) => ({
  reg: d._id,
  total: d.total,
  tier: d.tier,
  until: d.until ? d.until.toISOString() : "forever",
  active: isActive(d, now) ? "yes" : "no",
});

const client = new MongoClient(uri, { serverSelectionTimeoutMS: 8000 });
try {
  await client.connect();
  const col = client.db(flags.db || DEFAULT_DB).collection("supporters");
  const now = new Date();
  if (cmd === "list") {
    const docs = await col.find().sort({ total: -1 }).toArray();
    if (docs.length) console.table(docs.map((d) => show(d, now)));
    else console.log("no supporters");
  } else if (cmd === "remove") {
    const r = await col.deleteOne({ _id: reg });
    console.log(r.deletedCount ? `removed ${reg}` : `${reg} was not a supporter`);
  } else {
    const old = await col.findOne({ _id: reg });
    const payments = [...(old?.payments ?? []), { amount, at: now, ...(flags.ref ? { ref: flags.ref } : {}) }];
    const total = payments.reduce((n, p) => n + p.amount, 0);
    const tier = tierFor(total);
    if (!tier) die(`total ₹${total} is below the ₹10 minimum; nothing saved`);
    let end = null;
    if (tier === "semester") {
      end = until ?? semesterEnd(now);
      // A later payment never shortens what they already have.
      if (!until && old?.until && old.until > end) end = old.until;
    } else if (until) console.log("note: --until is ignored for lifetime/patron");
    const doc = { total, tier, until: end, at: now, payments };
    await col.updateOne({ _id: reg }, { $set: doc }, { upsert: true });
    console.table([show({ _id: reg, ...doc }, now)]);
  }
} catch (e) {
  die(`failed: ${e instanceof Error ? e.name : "error"}`); // never print the URI
} finally {
  await client.close();
}
