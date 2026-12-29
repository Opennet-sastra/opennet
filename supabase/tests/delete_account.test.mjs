// Tests for supabase/migrations/*_delete_my_account.sql on PGlite.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { PGlite } from "@electric-sql/pglite";

const MIGRATIONS = new URL("../migrations/", import.meta.url);
const migration = readdirSync(MIGRATIONS)
  .filter((f) => /map_friends|_feedback|_delete_my_account/.test(f))
  .sort()
  .map((f) => readFileSync(new URL(f, MIGRATIONS), "utf8"))
  .join("\n");

const AUTH_STUB = `
  create role anon nologin;
  create role authenticated nologin;
  create schema auth;
  create table auth.users (id uuid primary key, email text, raw_user_meta_data jsonb);
  create function auth.uid() returns uuid language sql stable as
    $$ select nullif(current_setting('request.jwt.claim.sub', true), '')::uuid $$;
  grant usage on schema auth, public to anon, authenticated;
  grant execute on function auth.uid() to anon, authenticated;
`;
const A = "aaaaaaaa-0000-4000-8000-000000000001";
const B = "bbbbbbbb-0000-4000-8000-000000000002";

async function setup() {
  const db = new PGlite();
  await db.exec(AUTH_STUB);
  await db.exec(migration);
  await db.query("insert into auth.users (id, email) values ($1, 'a@example.com'), ($2, 'b@example.com')", [A, B]);
  await db.query("insert into public.friendships (user_id, friend_id) values ($1, $2), ($2, $1)", [A, B]);
  for (const id of [A, B]) {
    await db.query("insert into public.presence (user_id, zone_id) values ($1, 'library')", [id]);
    await db.query(
      `insert into public.feedback (kind, title, body, app_version, platform, install_id, user_id)
       values ('bug', 'Map is blank', 'The map shows nothing.', '1.6.3', 'Android 14', repeat('a', 32), $1)`,
      [id],
    );
  }
  return db;
}

async function call(db, uid) {
  await db.query("select set_config('request.jwt.claim.sub', $1, false)", [uid ?? ""]);
  await db.exec(`set role ${uid ? "authenticated" : "anon"}`);
  try {
    await db.query("select public.delete_my_account()");
  } finally {
    await db.exec("reset role");
  }
}
const ids = async (db, sql) => (await db.query(sql)).rows.map((r) => r.id);

test("deletes everything about the caller and nobody else", async () => {
  const db = await setup();
  await call(db, A);
  assert.deepEqual(await ids(db, "select id from auth.users"), [B]);
  assert.deepEqual(await ids(db, "select id from public.profiles"), [B]);
  assert.deepEqual(await ids(db, "select user_id as id from public.presence"), [B]);
  assert.deepEqual(await ids(db, "select user_id as id from public.feedback"), [B]);
  assert.deepEqual(await ids(db, "select user_id as id from public.friendships"), []);
  await call(db, A); // again: nothing left, no error
  assert.deepEqual(await ids(db, "select id from auth.users"), [B]);
});

test("needs a signed-in user", async () => {
  const db = await setup();
  await assert.rejects(call(db, null), /permission denied/);
  assert.equal((await ids(db, "select id from auth.users")).length, 2);
});
