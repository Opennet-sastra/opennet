import unittest

from menu_csv_to_sql import MEALS, WEEKDAYS, clean_item, parse_csv

HEADER = "day,meal,food_items\n"


def full_week(override=None):
    rows = [f"{d},{m},A|B" for d in WEEKDAYS for m in MEALS]
    if override:
        rows = override(rows)
    return HEADER + "\n".join(rows)


class CleanItem(unittest.TestCase):
    def test_whitespace_and_brackets(self):
        self.assertEqual(clean_item("  Sevai (Lemon / Vegetable )"), "Sevai (Lemon / Vegetable)")
        self.assertEqual(clean_item("Vazhakkai Bajji ( 2 Nos)"), "Vazhakkai Bajji (2 Nos)")
        self.assertEqual(clean_item("Lemon Juice/ Banana"), "Lemon Juice/ Banana")


class ParseCsv(unittest.TestCase):
    def test_full_week(self):
        menu = parse_csv(full_week())
        self.assertEqual(len(menu), 28)
        self.assertEqual(menu[(1, "breakfast")], ["A", "B"])
        self.assertIn((7, "dinner"), menu)   # Sunday = ISO 7

    def test_items_keep_order_and_drop_blanks(self):
        menu = parse_csv(full_week(lambda r: ["monday,lunch,Rice| |Curd|"] + r[:1] + r[2:]))
        self.assertEqual(menu[(1, "lunch")], ["Rice", "Curd"])

    def test_case_insensitive_day_and_meal(self):
        menu = parse_csv(full_week(lambda r: ["Monday,Breakfast,X"] + r[1:]))
        self.assertEqual(menu[(1, "breakfast")], ["X"])

    def test_rejects_gaps_duplicates_and_empties(self):
        with self.assertRaises(ValueError):
            parse_csv(full_week(lambda r: r[:-1]))                       # missing Sunday dinner
        with self.assertRaises(ValueError):
            parse_csv(full_week(lambda r: r + ["monday,lunch,X"]))       # duplicate
        with self.assertRaises(ValueError):
            parse_csv(full_week(lambda r: ["monday,breakfast, | "] + r[1:]))  # no items
        with self.assertRaises(ValueError):
            parse_csv(full_week(lambda r: ["funday,lunch,X"] + r[1:]))   # unknown day
        with self.assertRaises(ValueError):
            parse_csv("d,m,f\n")                                         # bad header


if __name__ == "__main__":
    unittest.main()
