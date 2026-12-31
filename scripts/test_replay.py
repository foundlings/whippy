import unittest
from collections import Counter

from oracle import Site
from replay import exact, report, validate_arrayvec_holdout, validate_holdout


class Replay(unittest.TestCase):
    def setUp(self):
        self.first = Site("clippy::integer_division", "udiv128.rs", 38, 27)
        self.second = Site("clippy::integer_division", "udiv128.rs", 44, 27)
        self.other = Site("clippy::cast_possible_truncation", "udiv128.rs", 39, 18)
        self.expected = Counter([self.first, self.first, self.second, self.other])

    def test_arrayvec_library_projection_requires_exact_test_fill(self):
        from replay import arrayvec_library

        fill = dict(code="clippy::manual_slice_fill", mode="test", severity="warning",
                    path="src/char.rs", line=65, column=13)
        normal = dict(fill, mode="normal", line=12)
        original = dict(diagnostics=[normal, fill])
        self.assertEqual(arrayvec_library(original)["diagnostics"], [normal])
        self.assertEqual(original["diagnostics"], [normal, fill])
        for cases in ([], [fill, fill], [dict(fill, column=14)], [dict(fill, mode="normal")],
                      [dict(fill, severity="error")], [dict(fill, code="clippy::other")]):
            with self.subTest(cases=cases), self.assertRaises(ValueError):
                arrayvec_library(dict(diagnostics=[normal, *cases]))

    def test_only_exact_multiset_passes(self):
        self.assertTrue(exact(self.expected, self.expected))
        self.assertFalse(exact(self.expected, Counter([self.first, self.second, self.other])))
        self.assertFalse(exact(self.expected, self.expected + Counter([self.first])))
        shifted = Counter([self.first, self.first,
                           Site(self.second.lint, self.second.path,
                                self.second.line + 1, self.second.column), self.other])
        self.assertFalse(exact(self.expected, shifted))
        wrong_lint = Counter([self.first, self.first,
                              Site("clippy::identity_op", self.second.path,
                                   self.second.line, self.second.column), self.other])
        self.assertFalse(exact(self.expected, wrong_lint))

    def test_mutations_report_per_lint_deficits_and_extras(self):
        missing_duplicate = report(self.expected,
                                   Counter([self.first, self.second, self.other]))
        self.assertEqual(missing_duplicate["clippy::integer_division"],
                         {"found": 2, "missed": 1, "false": 0})
        extra_duplicate = report(self.expected, self.expected + Counter([self.first]))
        self.assertEqual(extra_duplicate["clippy::integer_division"],
                         {"found": 3, "missed": 0, "false": 1})
        shifted = Counter([self.first, self.first,
                           Site(self.second.lint, self.second.path,
                                self.second.line + 1, self.second.column), self.other])
        shifted_report = report(self.expected, shifted)
        self.assertEqual(shifted_report["clippy::integer_division"],
                         {"found": 2, "missed": 1, "false": 1})
        wrong_lint = Counter([self.first, self.first,
                              Site("clippy::identity_op", self.second.path,
                                   self.second.line, self.second.column), self.other])
        wrong_report = report(self.expected, wrong_lint)
        self.assertEqual(wrong_report["clippy::integer_division"],
                         {"found": 2, "missed": 1, "false": 0})
        self.assertEqual(wrong_report["clippy::identity_op"],
                         {"found": 0, "missed": 0, "false": 1})

    def test_independent_holdout_has_pinned_source_and_license_provenance(self):
        from pathlib import Path
        self.assertEqual(validate_holdout(Path(__file__).resolve().parents[1]),
                         Path(__file__).resolve().parents[1] /
                         "corpus" / "holdout" / "itoa-udiv128.rs")

    def test_exact_positive_holdout_has_pinned_source_and_license_provenance(self):
        from pathlib import Path
        self.assertEqual(validate_arrayvec_holdout(Path(__file__).resolve().parents[1]),
                         Path(__file__).resolve().parents[1] /
                         "corpus" / "holdout" / "arrayvec" / "src")


if __name__ == "__main__":
    unittest.main()
