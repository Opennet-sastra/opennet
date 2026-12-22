# Database migrations

The hosted Supabase schema is `supabase/migrations/*.sql`, applied in filename
order. The **Database migrations** workflow (`.github/workflows/migrations.yml`)
applies new files for you:

| When | What it does |
|---|---|
| Pull request touching `supabase/migrations/` | Runs the PGlite tests, then a **dry run** that lists the files it would apply |
| Merge to `main` | Tests, then **applies** them (`supabase db push`) |
| Actions → Database migrations → Run workflow | Same as a merge, from any branch |

Supabase records each applied file by the timestamp in its name, in
`supabase_migrations.schema_migrations`, so a file is never applied twice.

## Writing one

1. New file `supabase/migrations/<YYYYMMDDHHMMSS>_<name>.sql`. Never edit a
   file that is already applied: write a new one.
2. Keep it safe for the app version people already have (old apps keep calling
   the old functions), because the migration goes live at merge, before the
   next release reaches phones.
3. Open the pull request and read the dry run in the workflow log.
4. Merge. The workflow applies it.

## One-time setup

The workflow needs one repository secret. Without it every job is skipped,
which is what happens on forks and on the public repo.

1. Create a token at <https://supabase.com/dashboard/account/tokens>.
2. Add it as the `SUPABASE_ACCESS_TOKEN` secret:

   ```bash
   gh secret set SUPABASE_ACCESS_TOKEN --repo megabyte44/opennet-dev
   ```

The CLI uses the token to create a temporary database login, so no database
password is needed. If a run fails with a password or login error, also set
`SUPABASE_DB_PASSWORD` (Supabase dashboard → Project Settings → Database).

## Applying by hand (MCP or SQL editor)

If you apply a migration any other way, record it under the **filename's**
timestamp, or the workflow will try to apply it again. The Supabase MCP
`apply_migration` tool records the time it ran, so fix the version afterwards:

```sql
update supabase_migrations.schema_migrations
   set version = '20261220120000'   -- the file's timestamp
 where name = 'friends_v2';
```

Or with the CLI: `supabase migration repair --status applied <version> --remote=<project ref>`.
