import unittest

from oracle import Site, compare
from rule_counts import counts, require_compiler_controls, require_rustc_only


class RuleCounts(unittest.TestCase):
    def test_names_and_repeated_occurrences_are_distinct(self):
        a, b, c = (Site(name, "a.rs", 2, 3) for name in
                   ("clippy::first", "clippy::second", "unsafe_code"))
        rows = compare([a, a, b, c], [a, c, c], {"dead_code", "clippy::other"})
        self.assertEqual(counts(rows, "clippy"),
                         dict(names=2, expected=3, matched=1, missed=2, extras=0))
        self.assertEqual(counts(rows, "rustc"),
                         dict(names=1, expected=1, matched=1, missed=0, extras=1))
        with self.assertRaises(ValueError):
            counts(rows, "other")

    def test_each_compiler_control_is_required(self):
        reference = [
            Site(lint, "main.rs", line, column) for lint, line, column in [
                ("unexpected_cfgs", 7, 7), ("unused_imports", 5, 5), ("unsafe_code", 12, 1),
                ("unreachable_patterns", 37, 9), ("unused_variables", 28, 25),
                ("dead_code", 10, 4), ("dead_code", 12, 11), ("dead_code", 59, 8),
                ("dropping_copy_types", 43, 5), ("unfulfilled_lint_expectations", 14, 10),
                ("unfulfilled_lint_expectations", 47, 10),
            ]
        ]
        require_rustc_only(reference, reference[:-1])
        for bad in (reference, reference[:-2], reference[:-1] + reference[:1]):
            with self.assertRaises(ValueError):
                require_rustc_only(reference, bad)
        names = {item.lint for item in reference}
        require_compiler_controls(reference, reference, names)
        for index, site in enumerate(reference):
            missing = reference[:index] + reference[index + 1:]
            with self.subTest(site=site), self.assertRaises(ValueError):
                require_compiler_controls(missing, reference, names)
            with self.assertRaises(ValueError):
                require_compiler_controls(reference, reference, names - {site.lint})
            with self.assertRaises(ValueError):
                require_compiler_controls(reference, reference + [site], names)
        for index in (0, 4, 9, 10):
            with self.assertRaises(ValueError):
                require_compiler_controls(reference, reference[:index] + reference[index + 1:], names)
        for must_match in ["unused_variables", "unsafe_code", "unused_imports", "dropping_copy_types",
                           "unreachable_patterns", "unfulfilled_lint_expectations"]:
            with self.assertRaises(ValueError):
                require_compiler_controls(reference,
                                          [s for s in reference if s.lint != must_match], names)
