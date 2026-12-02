import unittest

from parse_calendar_pdf import classify_cell


class ClassifyCell(unittest.TestCase):
    def test_blank_is_no_classes(self):
        c = classify_cell("")
        self.assertEqual(c.day_kind, "no_classes")
        self.assertEqual(c.events, [])
        self.assertEqual(classify_cell(None).day_kind, "no_classes")

    def test_plain_number(self):
        c = classify_cell("12")
        self.assertEqual((c.day_kind, c.day_no, c.follows), ("instructional", 12, None))

    def test_saturday_follows(self):
        for raw, wd in (("3 - Mon", 1), ("62 -Thu", 4), ("57- Fri", 5), ("46\n- Wed", 3)):
            c = classify_cell(raw)
            self.assertEqual((c.day_kind, c.follows), ("instructional", wd), raw)

    def test_cia_is_a_labelled_no_class_day(self):
        for raw in ("CIA I", "CIA II", "CIA III"):
            c = classify_cell(raw)
            self.assertEqual((c.day_kind, c.label, c.day_no), ("no_classes", raw, None))
            self.assertEqual(c.events, [])

    def test_cia_with_note(self):
        c = classify_cell("CIA II\nRelease of Exam\nSchedule")
        self.assertEqual((c.day_kind, c.label), ("no_classes", "CIA II"))
        self.assertEqual([e.title for e in c.events], ["Release of Exam Schedule"])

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
        self.assertEqual((c.day_kind, c.day_no, c.events[0].category), ("instructional", 75, "notice"))

    def test_number_always_means_classes(self):
        c = classify_cell("40 Deepavali")
        self.assertEqual((c.day_kind, c.day_no, c.label), ("instructional", 40, "Deepavali"))
        self.assertIsNone(c.unmapped)

    def test_exam_starts_are_dropped(self):
        for raw in ("Odd Semester\nExam Starts", "Lab Exam\nStarts", "Even Semester\nArrear Exam\nStarts"):
            c = classify_cell(raw)
            self.assertEqual((c.day_kind, c.events, c.unmapped), ("no_classes", [], None), raw)

    def test_milestones_without_number_are_no_classes(self):
        for raw in ("Internship\nStarts", "TLC - Internal\nProject", "Release of\nNominal Roll"):
            c = classify_cell(raw)
            self.assertEqual(c.day_kind, "no_classes", raw)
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
