#!/usr/bin/env python3
"""Convert SASTRA's official academic-calendar PDF into Supabase seed SQL.

    python3 -I tools/calendar/parse_calendar_pdf.py <pdf> --out supabase/seed/calendar_tnj_2026_27.sql
    python3 -I tools/calendar/parse_calendar_pdf.py <pdf> --check      # report only, write nothing

Semantics follow docs/features/academic-calendar.md:
  * a date/track with no `calendar_days` row is UNKNOWN, never an implicit holiday
    (blank cells therefore produce no row);
  * `follows_weekday` is ISO (Mon=1) and only set on instructional days
    written like "3 - Mon";
  * semester bounds are explicit rows derived from the instructional-day counter.

Needs pdfplumber (pip install pdfplumber). Everything else is stdlib.
"""
from __future__ import annotations

import argparse
import datetime as dt
import os
import re
import sys
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from typing import Optional

ACADEMIC_YEAR = "2026-27"
CAMPUS = "thanjavur"

# PDF column order (after Date, Day). Ids are stable keys, not derived from headers.
TRACKS = [
    # id, label, audience, first_year
    ("tnj-eng", "B.Tech / M.Tech (Intg.) / B.Optom. / M.Tech / M.C.A. / M.Sc. / M.Sc. (Intg. IV & V Year)",
     "Engineering & Technology", False),
    ("tnj-mba", "M.B.A.", "Management", False),
    ("tnj-sci-com", "B.Sc. / B.Com. (CA) / B.Com. (BFSI) / M.Sc. (Intg. I to III Year)",
     "Arts, Science & Commerce", False),
    ("tnj-bed-4", "B.A.,B.Ed. / B.Sc.,B.Ed. (IV Year)", "Education (B.Ed. Integrated)", False),
    ("tnj-bed-2-3", "B.A.,B.Ed. / B.Sc.,B.Ed. (II & III Year)", "Education (B.Ed. Integrated)", False),
    ("tnj-bed-1", "B.Com.,B.Ed. / B.Sc.,B.Ed. (I Year)", "Education (B.Ed. Integrated)", True),
    ("tnj-law-2-5", "BA / BBA / B.Com.,LL.B. (Hons.) (II to V Year)", "Law", False),
    ("tnj-law-1", "BA / BBA / B.Com.,LL.B. (Hons.) (I Year)", "Law", True),
    ("tnj-btech-1", "B.Tech / M.Tech (Intg.) (I Year)", "Engineering & Technology", True),
]

WEEKDAYS = {"Mon": 1, "Tue": 2, "Wed": 3, "Thu": 4, "Fri": 5}
DOW = {"Mon": 1, "Tue": 2, "Wed": 3, "Thu": 4, "Fri": 5, "Sat": 6, "Sun": 7}


# ── cell classifier ──────────────────────────────────────────────────────────

@dataclass
class Ev:
    title: str
    category: str                    # exam|holiday|fest|deadline|academic|notice
    exam_kind: Optional[str] = None
    note: Optional[str] = None


@dataclass
class Cell:
    raw: str
    day_kind: Optional[str] = None   # instructional|holiday|exam|no_classes|None (no row)
    day_no: Optional[int] = None
    follows: Optional[int] = None
    label: Optional[str] = None
    events: list = field(default_factory=list)
    unmapped: Optional[str] = None   # leftover / conflicting text
    semester_even_start: bool = False


# (regex, kind, title, extra). Matched at the start of the remaining text, in order.
_P = [
    (r"Independence Day", "holiday", "Independence Day", None),
    (r"Avani Avittam", "holiday", "Avani Avittam", None),
    (r"Gayathri Japam", "holiday", "Gayathri Japam", None),
    (r"Vinayagar Chaturti", "holiday", "Vinayagar Chaturti", None),
    (r"Gandhi Jayanthi", "holiday", "Gandhi Jayanthi", None),
    (r"Saraswathi Pooja", "holiday", "Saraswathi Pooja", None),
    (r"Deepavali", "holiday", "Deepavali", None),
    (r"Chr(?:i|is)tmas", "holiday", "Christmas", None),      # PDF spells "Chritmas"
    (r"New Year", "holiday", "New Year", None),
    (r"Boghi", "holiday", "Boghi", None),
    (r"Pongal", "holiday", "Pongal", None),
    (r"Republic Day", "holiday", "Republic Day", None),
    (r"Tamil New Year", "holiday", "Tamil New Year", None),
    (r"Colosseum", "fest", "Colosseum", None),
    (r"Daksh", "fest", "Daksh", None),
    (r"Kuruksastra", "fest", "Kuruksastra", None),
    (r"Nani Palkhivala Moot Competition", "fest", "Nani Palkhivala Moot Competition", None),
    (r"CIA III", "cia", "CIA III", "cia3"),
    (r"CIA II", "cia", "CIA II", "cia2"),
    (r"CIA I", "cia", "CIA I", "cia1"),
    (r"Odd Semester Arrear Exam Starts", "examstart", "Odd Semester Arrear Exam Starts", "arrear"),
    (r"Even Semester Arrear Exam Starts", "examstart", "Even Semester Arrear Exam Starts", "arrear"),
    (r"Odd Semester Exam Starts", "examstart", "Odd Semester Exam Starts", "end_semester"),
    (r"Even Semester Exam Starts", "examstart", "Even Semester Exam Starts", "end_semester"),
    (r"Semester Exam Starts", "examstart", "Semester Exam Starts", "end_semester"),
    (r"Lab Exam Starts", "examstart", "Lab Exam Starts", "lab"),
    (r"Exam Fee Remittance Starts", "deadline", "Exam Fee Remittance Starts", None),
    (r"Last Date for Exam Fee Remittance without fine", "deadline",
     "Last Date for Exam Fee Remittance without fine", None),
    (r"Last Date for Exam Fee Remittance with fine", "deadline",
     "Last Date for Exam Fee Remittance with fine", None),
    (r"Release of Exam Schedule", "notice", "Release of Exam Schedule", None),
    (r"Release of Nominal Roll", "notice", "Release of Nominal Roll", None),
    (r"Vijaya Dasami", "notice", "Vijaya Dasami", None),
    (r"Internship Starts", "academic", "Internship Starts", None),
    (r"Internship Ends", "academic", "Internship Ends", None),
    (r"Internship Evaluation for IV Year", "academic", "Internship Evaluation for IV Year", None),
    (r"TLC - Internal Project", "academic", "TLC - Internal Project", None),
    (r"Orientation", "label", "Orientation", None),
    (r"Even Semester Starts", "evenstart", "Even Semester Starts", None),
]
_PC = [(re.compile(p, re.I), k, t, x) for p, k, t, x in _P]
_NUM = re.compile(r"^(\d+)\s*(?:-\s*(Mon|Tue|Wed|Thu|Fri)\b)?", re.I)
_SEP = " \t-/|,;:"


def classify_cell(text: Optional[str]) -> Cell:
    """Map one table cell to a day row (or none) plus events. Pure function."""
    raw = " ".join((text or "").split())
    cell = Cell(raw=raw)
    if not raw:
        return cell
    rest = raw
    m = _NUM.match(rest)
    if m:
        cell.day_no = int(m.group(1))
        if m.group(2):
            cell.follows = WEEKDAYS[m.group(2).title()]
        rest = rest[m.end():].lstrip(_SEP)
    specs = []
    while rest:
        for rx, kind, title, extra in _PC:
            mm = rx.match(rest)
            if mm:
                specs.append((kind, title, extra))
                rest = rest[mm.end():].lstrip(_SEP)
                break
        else:
            cell.unmapped = rest
            break
    for kind, title, extra in specs:
        if kind == "label":
            cell.label = title
        elif kind == "evenstart":
            cell.semester_even_start = True
            cell.events.append(Ev(title, "academic"))
        elif kind == "cia":
            cell.events.append(Ev(title, "exam", extra))
        elif kind == "examstart":
            note = "Start date only; the calendar does not publish the end of the exam period."
            cell.events.append(Ev(title, "exam", extra, note))
        else:
            cell.events.append(Ev(title, kind))
    day_specs = [e for e in cell.events if e.category in ("holiday", "fest")]
    exam_day = [e for e in cell.events if e.category == "exam"]
    if cell.day_no is not None:
        cell.day_kind = "instructional"
        if day_specs or exam_day:
            cell.unmapped = (cell.unmapped or "") + " [number combined with holiday/fest/exam]"
    elif day_specs:
        cell.day_kind = "holiday" if day_specs[0].category == "holiday" else "no_classes"
        cell.label = day_specs[0].title
    elif exam_day:
        cell.day_kind = "exam"
        cell.label = exam_day[0].title
    if cell.day_kind != "instructional" and cell.follows is not None:
        cell.unmapped = (cell.unmapped or "") + " [weekday without number]"
    return cell


# ── PDF extraction ───────────────────────────────────────────────────────────

def _import_pdfplumber():
    try:
        import pdfplumber
    except ImportError:
        import site
        sys.path.append(site.getusersitepackages())   # `python3 -I` drops user site
        try:
            import pdfplumber
        except ImportError:
            sys.exit("pdfplumber is required: pip install --user pdfplumber")
    return pdfplumber


def extract_rows(pdf_path: str):
    pdfplumber = _import_pdfplumber()
    rows = []
    with pdfplumber.open(pdf_path) as pdf:
        for page in pdf.pages:
            for table in page.extract_tables():
                for r in table:
                    if r and r[0] and re.fullmatch(r"\d\d-\d\d-\d{4}", r[0].strip()):
                        if len(r) != 2 + len(TRACKS):
                            sys.exit(f"unexpected column count {len(r)} on {r[0]}")
                        rows.append(r)
    return rows


# ── build ────────────────────────────────────────────────────────────────────

@dataclass
class Track:
    id: str
    days: dict = field(default_factory=dict)       # date -> Cell (rows to emit)
    cells: dict = field(default_factory=dict)      # date -> Cell (all, incl. rowless)
    events: list = field(default_factory=list)     # (start, end, Ev)
    semesters: list = field(default_factory=list)
    seqs: list = field(default_factory=list)
    issues: list = field(default_factory=list)


def parse_date(s: str) -> dt.date:
    d, m, y = s.strip().split("-")
    return dt.date(int(y), int(m), int(d))


def build(rows):
    tracks = [Track(t[0]) for t in TRACKS]
    unmapped, notes = [], []
    for r in rows:
        date = parse_date(r[0])
        dow = DOW[r[1].strip()[:3]]
        if date.isoweekday() != dow:
            notes.append(f"{date}: Day column says {r[1]} but date is weekday {date.isoweekday()}")
        for t, text in zip(tracks, r[2:]):
            c = classify_cell(text)
            if c.unmapped:
                unmapped.append((date, t.id, c.raw, c.unmapped))
            t.cells[date] = c
            if c.day_kind and not c.unmapped:
                t.days[date] = c
    for t in tracks:
        _build_events(t)
        _build_semesters(t)
    return tracks, unmapped, notes


def _build_events(t: Track):
    # windows: consecutive-date holidays/fests, CIA runs (weekend gaps with no row allowed)
    by_title = defaultdict(list)
    singles = []
    for date in sorted(t.cells):
        c = t.cells[date]
        if c.unmapped:
            continue
        for e in c.events:
            if e.category in ("holiday", "fest") or (e.category == "exam" and e.exam_kind.startswith("cia")):
                by_title[(e.category, e.exam_kind, e.title)].append(date)
            else:
                singles.append((date, date, e))
    one = dt.timedelta(days=1)
    for (cat, kind, title), dates in by_title.items():
        run = [dates[0]]
        for d in dates[1:]:
            gap = [run[-1] + one * i for i in range(1, (d - run[-1]).days)]
            ok = (d - run[-1]).days == 1 or (
                cat == "exam" and all(g.isoweekday() >= 6 and g not in t.days for g in gap))
            if ok:
                run.append(d)
            else:
                t.events.append((run[0], run[-1], Ev(title, cat, kind)))
                run = [d]
        t.events.append((run[0], run[-1], Ev(title, cat, kind)))
    # pair Internship Starts with the next Internship Ends on the same track
    starts = sorted((s for s in singles if s[2].title == "Internship Starts"), key=lambda x: x[0])
    ends = sorted((s for s in singles if s[2].title == "Internship Ends"), key=lambda x: x[0])
    for s in starts:
        e = next((x for x in ends if x[0] >= s[0]), None)
        if e:
            ends.remove(e)
            singles.remove(s)
            singles.remove(e)
            singles.append((s[0], e[0], Ev("Internship", "academic")))
    t.events.extend(singles)
    t.events.sort(key=lambda x: (x[0], x[1], x[2].title))


def _build_semesters(t: Track):
    inst = sorted(d for d, c in t.days.items() if c.day_kind == "instructional")
    seqs, cur = [], []
    for d in inst:
        if cur and t.days[d].day_no == 1:
            seqs.append(cur)
            cur = []
        cur.append(d)
    if cur:
        seqs.append(cur)
    t.seqs = seqs
    for i, seq in enumerate(seqs):
        even = any(t.cells[d].semester_even_start for d in seq)
        term = "even" if even else ("odd" if i == 0 else "even")
        if i >= 2:
            t.issues.append(f"more than two instructional-day sequences (starting {seq[0]})")
        nxt = seqs[i + 1][0] if i + 1 < len(seqs) else dt.date.max
        ex = sorted(s for s, _, ev in t.events
                    if ev.category == "exam" and ev.exam_kind in ("end_semester", "lab")
                    and seq[0] < s < nxt)
        t.semesters.append(dict(term=term, starts_on=seq[0], ends_on=seq[-1],
                                exams_start=ex[0] if ex else None, exams_end=None))
    terms = [s["term"] for s in t.semesters]
    if len(set(terms)) != len(terms):
        t.issues.append(f"duplicate semester terms {terms}")


# ── validation ───────────────────────────────────────────────────────────────

def validate(tracks):
    lines, gaps = [], []
    for ti, t in enumerate(tracks, 1):
        kinds = Counter(c.day_kind for c in t.days.values())
        cats = Counter(ev.category for _, _, ev in t.events)
        lines.append(f"[{ti}] {t.id}: day rows={sum(kinds.values())} "
                     + " ".join(f"{k}={kinds.get(k, 0)}" for k in
                                ("instructional", "holiday", "exam", "no_classes", "vacation"))
                     + " | events " + " ".join(f"{k}={v}" for k, v in sorted(cats.items())))
        for s, seq in zip(t.semesters, t.seqs):
            nums = [t.days[d].day_no for d in seq]
            lines.append(f"      {s['term']:4} {s['starts_on']}..{s['ends_on']} max_day_no={max(nums)} "
                         f"exams_start={s['exams_start']}")
            for (d0, n0), (d1, n1) in zip(zip(seq, nums), zip(seq[1:], nums[1:])):
                if n1 != n0 + 1:
                    exam_rows = sum(1 for d, c in t.days.items() if d0 < d < d1 and c.day_kind == "exam")
                    gaps.append((t.id, s["term"], d0, n0, d1, n1, exam_rows))
        for msg in t.issues:
            lines.append(f"      ISSUE: {msg}")
    return lines, gaps


# ── SQL ──────────────────────────────────────────────────────────────────────

def q(v):
    if v is None:
        return "null"
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, int):
        return str(v)
    if isinstance(v, dt.date):
        return f"'{v.isoformat()}'"
    return "'" + str(v).replace("'", "''") + "'"


def emit_sql(tracks, pdf_name):
    out = [f"-- Generated by tools/calendar/parse_calendar_pdf.py from {pdf_name}; do not edit by hand.",
           "-- Idempotent: removes these calendars (children cascade) and re-inserts them.",
           "-- Run as the postgres/service role (anon cannot write).",
           "begin;", ""]
    ids = ", ".join(q(t.id) for t in tracks)
    out.append(f"delete from public.calendars where id in ({ids});")
    out.append("")
    out.append("insert into public.calendars (id, campus, label, audience, first_year, sort_order) values")
    out.append(",\n".join(
        f"  ({q(t.id)}, {q(CAMPUS)}, {q(lab)}, {q(aud)}, {q(fy)}, {(i + 1) * 10})"
        for i, (t, (_, lab, aud, fy)) in enumerate(zip(tracks, TRACKS))) + ";")
    out.append("")
    day_rows = []
    for t in tracks:
        for d in sorted(t.days):
            c = t.days[d]
            day_rows.append(f"  ({q(t.id)}, {q(d)}, {q(c.day_kind)}::public.calendar_day_kind, "
                            f"{q(c.follows)}, {q(c.day_no)}, {q(c.label)})")
    out.append("insert into public.calendar_days "
               "(calendar_id, date, kind, follows_weekday, instructional_day_no, label) values")
    out.append(",\n".join(day_rows) + ";")
    out.append("")
    ev_rows = []
    for t in tracks:
        for s, e, ev in t.events:
            ek = f"{q(ev.exam_kind)}::public.calendar_exam_kind" if ev.exam_kind else "null"
            ev_rows.append(f"  ({q(t.id)}, {q(ev.title)}, {q(ev.category)}::public.calendar_event_category, "
                           f"{ek}, {q(s)}, {q(e)}, {q(ev.note)})")
    out.append("insert into public.calendar_events "
               "(calendar_id, title, category, exam_kind, starts_on, ends_on, note) values")
    out.append(",\n".join(ev_rows) + ";")
    out.append("")
    sem_rows = []
    for t in tracks:
        for s in t.semesters:
            sem_rows.append(f"  ({q(t.id)}, {q(ACADEMIC_YEAR)}, {q(s['term'])}::public.calendar_term, "
                            f"{q(s['starts_on'])}, {q(s['ends_on'])}, {q(s['exams_start'])}, {q(s['exams_end'])})")
    out.append("insert into public.calendar_semesters "
               "(calendar_id, academic_year, term, starts_on, ends_on, exams_start, exams_end) values")
    out.append(",\n".join(sem_rows) + ";")
    out += ["", "commit;", ""]
    return "\n".join(out)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("pdf")
    ap.add_argument("--out", help="seed SQL path to write")
    ap.add_argument("--check", action="store_true", help="validate and report only; write nothing")
    a = ap.parse_args(argv)
    if not a.out and not a.check:
        ap.error("give --out or --check")
    rows = extract_rows(a.pdf)
    dates = {parse_date(r[0]) for r in rows}
    lo, hi = min(dates), max(dates)
    tracks, unmapped, notes = build(rows)
    print(f"rows: {len(rows)} ({lo} .. {hi}), tracks: {len(tracks)}")
    lines, gaps = validate(tracks)
    print("\n".join(lines))
    missing = [str(lo + dt.timedelta(n)) for n in range((hi - lo).days + 1)
               if lo + dt.timedelta(n) not in dates]
    print(f"missing dates in range: {missing or 'none'}")
    print(f"numbering gaps/duplicates ({len(gaps)}):")
    for g in gaps:
        why = "explained: skipped numbers == exam days between" if g[5] - g[3] - 1 == g[6] \
            else "UNEXPLAINED"
        print(f"  {g[0]} {g[1]}: {g[2]} day {g[3]} -> {g[4]} day {g[5]} ({g[6]} exam rows between; {why})")
    print(f"unmapped cells ({len(unmapped)}):")
    for d, tid, raw, left in unmapped:
        print(f"  {d} {tid}: {raw!r} (leftover: {left!r})")
    for n in notes:
        print("note:", n)
    if a.out:
        with open(a.out, "w", encoding="utf-8") as f:
            f.write(emit_sql(tracks, os.path.basename(a.pdf)))
        print(f"wrote {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
