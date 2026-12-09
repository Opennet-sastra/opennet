#!/usr/bin/env python3
"""Write a compact version of the mess menu seed, plus a query to verify it.

    python3 -I tools/mess/compact_seed.py tools/mess/data --out /tmp/mess_compact.sql

Same rows as supabase/seed/mess_menu.sql, but each meal's items are sent as one
`|`-separated string that Postgres splits back into the ordered jsonb list, so
it is about half the size (easy to paste into the SQL editor or send through
the Supabase MCP server).

After running it, run the printed verification query. Its md5 and count must
equal the printed expected values; if they don't, re-run the full seed.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import menu_csv_to_sql as M  # noqa: E402

VERIFY = ("select md5(string_agg(l, E'\\n' order by l collate \"C\")), count(*) from (select format("
          "'%s|%s|%s|%s|%s', mess_id, parity, weekday, meal, items::text) l from public.mess_menu) x;")


def compact_sql(menus: dict) -> str:
    q = M.q
    full = M.emit_sql(menus, "compact")
    # Reuse the messes + anchors statements from the full seed unchanged.
    head = full[full.index("delete from"):full.index("insert into public.mess_menu")].strip()
    rows = []
    for (mess_id, parity), menu in menus.items():
        for (wd, meal), items in sorted(menu.items()):
            if any("|" in i for i in items):
                sys.exit(f"{mess_id} {parity} {wd} {meal}: an item contains '|'; use the full seed")
            rows.append(f"({q(mess_id)},{q(parity)},{wd},{q(meal)},{q('|'.join(items))})")
    return ("begin;\n" + head + "\n"
            "insert into public.mess_menu (mess_id, parity, weekday, meal, items)\n"
            "select v.m, v.p::public.mess_parity, v.w, v.ml::public.mess_meal,\n"
            " (select jsonb_agg(jsonb_build_object('name', it) order by o)"
            " from unnest(string_to_array(v.s, '|')) with ordinality u(it, o))\n"
            "from (values\n" + ",\n".join(rows) + "\n) v(m, p, w, ml, s);\ncommit;\n")


def expected(menus: dict):
    # jsonb::text renders as [{"name": "A"}, {"name": "B"}]
    lines = [f"{mess_id}|{parity}|{wd}|{meal}|"
             + json.dumps([{"name": i} for i in items], ensure_ascii=False, separators=(", ", ": "))
             for (mess_id, parity), menu in menus.items() for (wd, meal), items in menu.items()]
    return hashlib.md5("\n".join(sorted(lines)).encode()).hexdigest(), len(lines)


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("data_dir")
    ap.add_argument("--out", required=True, help="compact seed SQL path to write")
    a = ap.parse_args(argv)
    try:
        menus = M.load(a.data_dir)
    except (OSError, ValueError) as e:
        sys.exit(str(e))
    with open(a.out, "w", encoding="utf-8") as f:
        f.write(compact_sql(menus))
    md5, count = expected(menus)
    print(f"wrote {a.out} ({os.path.getsize(a.out)} bytes)")
    print(f"\nexpected mess_menu: md5 {md5}, count {count}\n  {VERIFY}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
