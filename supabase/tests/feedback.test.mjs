// Tests for supabase/migrations/*_feedback.sql on PGlite (see map_friends.test.mjs).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { PGlite } from "@electric-sql/pglite";

const MIGRATIONS = new URL("../migrations/", import.meta.url);
const migration = readdirSync(MIGRATIONS)
  .filter((f) => f.includes("_feedback"))
  .sort()
  .map((f) => readFileSync(new URL(f, MIGRATIONS), "utf8"))
  .join("\n");

const AUTH_STUB = `
  create role anon nologin;
  create role authenticated nologin;
  create schema auth;
  create table auth.users (id uuid primary key);
  create function auth.uid() returns uuid language sql stable as
    $$ select nullif(current_setting('request.jwt.claim.sub', true), '')::uuid $$;
  grant usage on schema auth, public to anon, authenticated;
  grant execute on function auth.uid() to anon, authenticated;
`;

const A = "aaaaaaaa-0000-4000-8000-000000000001";
const DEV1 = "0123456789abcdef0123456789abcdef";
const DEV2 = "fedcba9876543210fedcba9876543210";

async function setup() {
  const db = new PGlite();
  await db.exec(AUTH_STUB);
  await db.exec(migration);
  await db.query("insert into auth.users (id) values ($1)", [A]);
  return db;
}

async function as(db, uid, sql, params = []) {
  await db.exec("reset role");
  await db.query("select set_config('request.jwt.claim.sub', $1, false)", [uid ?? ""]);
  await db.exec(`set role ${uid ? "authenticated" : "anon"}`);
  try {
    return (await db.query(sql, params)).rows;
  } finally {
    await db.exec("reset role");
  }
}

const SUBMIT = "select public.submit_feedback($1, $2, $3, $4, '1.2.0', 'Android 14', $5) as id";
const send = (db, uid, dev, title = "Map is blank", kind = "bug", contact = null) =>
  as(db, uid, SUBMIT, [kind, title, "The map shows nothing after login.", contact, dev]);

test("anyone can send a report, nobody can read them back", async () => {
  const db = await setup();
  const [{ id }] = await send(db, null, DEV1, "  Map is blank  ", "bug", "  ");
  assert.ok(id > 0);
  await send(db, A, DEV2, "Add bus timings", "idea");
  const rows = (await db.query("select kind, title, contact, user_id from public.feedback order by id")).rows;
  assert.deepEqual(rows, [
    { kind: "bug", title: "Map is blank", contact: null, user_id: null },
    { kind: "idea", title: "Add bus timings", contact: null, user_id: A },
  ]);
  await assert.rejects(as(db, null, "select * from public.feedback"), /permission denied/);
  await assert.rejects(as(db, A, "select * from public.feedback"), /permission denied/);
  await assert.rejects(
    as(db, A, "insert into public.feedback (kind, title, body, app_version, platform, install_id) values ('bug','abc','0123456789','1','x',$1)", [DEV1]),
    /permission denied/,
  );
});

test("bad input is refused", async () => {
  const db = await setup();
  await assert.rejects(send(db, null, DEV1, "ab"), /check constraint/);
  await assert.rejects(send(db, null, DEV1, "Fine title", "spam"), /check constraint/);
  await assert.rejects(send(db, null, "not-an-id"), /check constraint/);
});

test("five a day per install and per account", async () => {
  const db = await setup();
  for (let i = 0; i < 5; i++) await send(db, null, DEV1);
  await assert.rejects(send(db, null, DEV1), /too many reports/);
  await send(db, null, DEV2); // another phone is fine

  for (let i = 0; i < 4; i++) await send(db, A, DEV2);
  // the account is at 4 + the install at 5 (one anonymous above)
  await assert.rejects(send(db, A, DEV2), /too many reports/);
  await db.query("update public.feedback set created_at = now() - interval '25 hours'");
  await send(db, A, DEV2);
});
