import unittest

from evidence import validate, totals


class Evidence(unittest.TestCase):
    def test_named_gaps_and_positive_control_before_exactness(self):
        counts = dict(found=1, missed=0, false=0)
        exact = dict(name="unsafe_code", status="exact")
        validate(exact, [counts])
        incomplete = dict(counts, missed=1)
        validate(dict(exact, status="partial", gap="unsafe extern attributes"), [incomplete])
        for row, scores in [
            (exact, [dict(counts, found=0)]),
            (exact, [dict(counts, false=1)]),
            (exact, [counts, incomplete]),
            (dict(exact, status="unsupported", gap="  "), [incomplete]),
            (dict(exact, status="partial"), [counts]),
            (dict(exact, status="unknown"), [counts]),
        ]:
            with self.subTest(row=row, scores=scores), self.assertRaises(ValueError):
                validate(row, scores)

    def test_missing_or_duplicate_capture_cannot_certify_a_replay(self):
        expected = {"a": 1, "b": 1}
        score = {"unsafe_code": dict(found=1, missed=0, false=0)}
        first = {"logs": {"a": score}}
        second = {"logs": {"b": score}}
        self.assertEqual(totals(expected, [first, second])["unsafe_code"]["found"], 2)
        for entries in [[first], [first, second, first], [first, {"logs": {"b": {}}}]]:
            with self.subTest(entries=entries), self.assertRaises(ValueError):
                totals(expected, entries)


if __name__ == "__main__":
    unittest.main()
