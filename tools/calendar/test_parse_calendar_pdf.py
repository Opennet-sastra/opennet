import unittest

from parse_calendar_pdf import classify_cell


class ClassifyCell(unittest.TestCase):
    def test_blank_is_unknown(self):
        c = classify_cell("")
        self.assertIsNone(c.day_kind)
        self.assertEqual(c.events, [])
        self.assertIsNone(classify_cell(None).day_kind)

    def test_plain_number(self):
        c = classify_cell("12")
        self.assertEqual((c.day_kind, c.day_no, c.follows), ("instructional", 12, None))

    def test_saturday_follows(self):
        for raw, wd in (("3 - Mon", 1), ("62 -Thu", 4), ("57- Fri", 5), ("46\n- Wed", 3)):
            c = classify_cell(raw)
            self.assertEqual((c.day_kind, c.follows), ("instructional", wd), raw)

    def test_cia(self):
        for raw, kind in (("CIA I", "cia1"), ("CIA II", "cia2"), ("CIA III", "cia3")):
            c = classify_cell(raw)
            self.assertEqual((c.day_kind, c.label, c.day_no), ("exam", raw, None))
            self.assertEqual(c.events[0].exam_kind, kind)

    def test_cia_with_note(self):
        c = classify_cell("CIA II\nRelease of Exam\nSchedule")
        self.assertEqual(c.day_kind, "exam")
        self.assertEqual([e.title for e in c.events], ["CIA II", "Release of Exam Schedule"])

    def test_holiday_and_christmas_spelling(self):
        self.assertEqual(classify_cell("Chritmas").label, "Christmas")
        c = classify_cell("Independence\nDay")
        self.assertEqual((c.day_kind, c.label, c.events[0].category), ("holiday", "Independence Day", "holiday"))

    def test_fest(self):
        c = classify_cell("Nani Palkhivala Moot\nCompetition")
        self.assertEqual((c.day_kind, c.events[0].category), ("no_classes", "fest"))

    def test_number_plus_note(self):
        c = classify_cell("50\nExam Fee\nRemittance\nStarts")
        self.assertEqual((c.day_kind, c.day_no), ("instructional", 50))
        self.assertEqual((c.events[0].category, c.events[0].title), ("deadline", "Exam Fee Remittance Starts"))
        c = classify_cell("72 - Wed\nLast Date for\nExam Fee\nRemittance\nwithout fine")
        self.assertEqual((c.follows, c.events[0].title), (3, "Last Date for Exam Fee Remittance without fine"))
        c = classify_cell("75 / Vijaya Dasami")
        self.assertEqual((c.day_no, c.events[0].category), (75, "notice"))

    def test_milestones(self):
        c = classify_cell("Odd Semester\nExam Starts")
        self.assertEqual((c.day_kind, c.events[0].exam_kind), ("exam", "end_semester"))
        self.assertEqual(classify_cell("Lab Exam\nStarts").events[0].exam_kind, "lab")
        self.assertEqual(classify_cell("Even Semester\nArrear Exam\nStarts").events[0].exam_kind, "arrear")

    def test_no_row_milestones(self):
        for raw in ("Internship\nStarts", "TLC - Internal\nProject", "Release of\nNominal Roll"):
            c = classify_cell(raw)
            self.assertIsNone(c.day_kind, raw)
            self.assertEqual(len(c.events), 1, raw)

    def test_number_with_label_and_semester_start(self):
        c = classify_cell("1 - Orientation")
        self.assertEqual((c.day_kind, c.day_no, c.label, c.follows), ("instructional", 1, "Orientation", None))
        c = classify_cell("1 - Even\nSemester Starts")
        self.assertEqual((c.day_no, c.semester_even_start), (1, True))
        c = classify_cell("1\nInternship Starts")
        self.assertEqual((c.day_no, c.events[0].title), (1, "Internship Starts"))

    def test_unknown_text_is_reported_not_guessed(self):
        c = classify_cell("Mystery Event")
        self.assertEqual(c.unmapped, "Mystery Event")


if __name__ == "__main__":
    unittest.main()
