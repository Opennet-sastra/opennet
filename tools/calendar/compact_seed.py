#!/usr/bin/env python3
"""Write a compact version of the calendar seed, plus a query to verify it.

    python3 -I tools/calendar/compact_seed.py path/to/T_Calendar-2627U1.pdf --out /tmp/calendar_compact.sql

The full seed (supabase/seed/calendar_2026_27.sql) is ~300 KB: too big to paste
into the Supabase SQL editor or send through the Supabase MCP server. This
writes the same rows in ~27 KB: per track, one letter per day (I/H/N), the
working-day numbers in order, and sparse Saturday-swap and label maps that
Postgres expands back into rows.

After running it, run the printed verification query. Its md5 and count must
equal the printed expected values; if they don't, the load is wrong (re-run the
full seed instead).
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import parse_calendar_pdf as P  # noqa: E402

KIND_LETTER = {"instructional": "I", "holiday": "H", "no_classes": "N"}

VERIFY = {
    "days": "select md5(string_agg(l, E'\\n' order by l collate \"C\")), count(*) from (select format("
            "'%s|%s|%s|%s|%s|%s', calendar_id, date, kind, follows_weekday, instructional_day_no, label) l "
            "from public.calendar_days) x;",
    "events": "select md5(string_agg(l, E'\\n' order by l collate \"C\")), count(*) from (select format("
              "'%s|%s|%s|%s|%s|%s', calendar_id, title, category, starts_on, ends_on, note) l "
              "from public.calendar_events) x;",
    "semesters": "select md5(string_agg(l, E'\\n' order by l collate \"C\")), count(*) from (select format("
                 "'%s|%s|%s|%s|%s', calendar_id, academic_year, term, starts_on, ends_on) l "
                 "from public.calendar_semesters) x;",
}


def _js(v) -> str:
    return P.q(json.dumps(v, ensure_ascii=False, separators=(",", ":"))) + "::jsonb"


def compact_sql(tracks) -> str:
    q = P.q
    out = ["begin;",
           f"delete from public.calendars where id in ({', '.join(q(t.id) for t in tracks)});",
           "insert into public.calendars (id, campus, label, audience, first_year, sort_order) values",
           ",\n".join(f"({q(t.id)},{q(P.CAMPUS)},{q(lab)},{q(aud)},{q(fy)},{(i + 1) * 10})"
                      for i, (t, (_, lab, aud, fy)) in enumerate(zip(tracks, P.TRACKS))) + ";"]
    vals = []
    for t in tracks:
        dates = sorted(t.days)
        d0 = dates[0]
        if any((d - d0).days != i for i, d in enumerate(dates)):
            sys.exit(f"{t.id}: dates are not contiguous; use the full seed")
        cells = [t.days[d] for d in dates]
        kinds = "".join(KIND_LETTER[c.day_kind] for c in cells)
        nums = ",".join(str(c.day_no) for c in cells if c.day_kind == "instructional")
        follows = {str(i): c.follows for i, c in enumerate(cells) if c.follows}
        labels = {str(i): c.label for i, c in enumerate(cells) if c.label}
        vals.append(f"({q(t.id)},{q(d0)}::date,{q(kinds)},'{{{nums}}}'::int[],{_js(follows)},{_js(labels)})")
    out.append(
        "insert into public.calendar_days (calendar_id, date, kind, follows_weekday, instructional_day_no, label)\n"
        "select t.cid, t.d0 + g.i,\n"
        "  (case substr(t.k, g.i+1, 1) when 'I' then 'instructional' when 'H' then 'holiday' "
        "else 'no_classes' end)::public.calendar_day_kind,\n"
        "  (t.fol->>g.i::text)::smallint,\n"
        "  case when substr(t.k, g.i+1, 1) = 'I' then "
        "t.nums[length(substr(t.k,1,g.i+1)) - length(replace(substr(t.k,1,g.i+1),'I',''))] end,\n"
        "  t.lab->>g.i::text\n"
        "from (values\n" + ",\n".join(vals) +
        "\n) t(cid, d0, k, nums, fol, lab), generate_series(0, length(t.k)-1) g(i);")
    # Identical events across tracks are sent once with the list of track ids.
    groups: dict = {}
    for t in tracks:
        for s, e, ev in t.events:
            groups.setdefault((ev.title, ev.category, s, e, ev.note), []).append(t.id)
    out.append(
        "insert into public.calendar_events (calendar_id, title, category, starts_on, ends_on, note)\n"
        "select unnest(x.ids), x.title, x.cat::public.calendar_event_category, x.s, x.e, x.note from (values\n"
        + ",\n".join(f"(array[{','.join(q(i) for i in ids)}],{q(ti)},{q(c)},{q(s)}::date,{q(e)}::date,{q(n)})"
                     for (ti, c, s, e, n), ids in groups.items())
        + "\n) x(ids, title, cat, s, e, note);")
    out.append(
        "insert into public.calendar_semesters (calendar_id, academic_year, term, starts_on, ends_on) values\n"
        + ",\n".join(f"({q(t.id)},{q(P.ACADEMIC_YEAR)},{q(s['term'])}::public.calendar_term,"
                     f"{q(s['starts_on'])}::date,{q(s['ends_on'])}::date)"
                     for t in tracks for s in t.semesters) + ";")
    out.append("commit;")
    return "\n".join(out) + "\n"


def expected(tracks) -> dict:
    """md5 + count per table, computed the same way as the VERIFY queries."""
    def n(v):
        return "" if v is None else str(v)

    def h(lines):
        return hashlib.md5("\n".join(sorted(lines)).encode()).hexdigest(), len(lines)

    return {
        "days": h([f"{t.id}|{d}|{c.day_kind}|{n(c.follows)}|{n(c.day_no)}|{n(c.label)}"
                   for t in tracks for d, c in t.days.items()]),
        "events": h([f"{t.id}|{e.title}|{e.category}|{s}|{x}|{n(e.note)}"
                     for t in tracks for s, x, e in t.events]),
        "semesters": h([f"{t.id}|{P.ACADEMIC_YEAR}|{s['term']}|{s['starts_on']}|{s['ends_on']}"
                        for t in tracks for s in t.semesters]),
    }


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("pdf")
    ap.add_argument("--out", required=True, help="compact seed SQL path to write")
    a = ap.parse_args(argv)
    tracks, unmapped, _ = P.build(P.extract_rows(a.pdf))
    if unmapped:
        sys.exit(f"{len(unmapped)} unmapped cells; run parse_calendar_pdf.py --check first")
    with open(a.out, "w", encoding="utf-8") as f:
        f.write(compact_sql(tracks))
    print(f"wrote {a.out} ({os.path.getsize(a.out)} bytes)")
    for table, (md5, count) in expected(tracks).items():
        print(f"\nexpected {table}: md5 {md5}, count {count}\n  {VERIFY[table]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
