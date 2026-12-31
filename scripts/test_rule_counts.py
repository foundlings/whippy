import unittest

from oracle import Site, compare
from rule_counts import counts, require_live_controls, require_rustc_only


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

    def test_each_live_control_is_required(self):
        reference = [
            Site(lint, "main.rs", line, column) for lint, line, column in [
                ("unexpected_cfgs", 7, 7), ("unused_imports", 5, 5), ("unsafe_code", 12, 1),
                ("unreachable_patterns", 37, 9), ("unused_variables", 28, 25),
                ("dead_code", 10, 4), ("dead_code", 12, 11), ("dead_code", 59, 8),
                ("dropping_copy_types", 43, 5), ("unfulfilled_lint_expectations", 14, 10),
                ("while_true", 63, 5), ("redundant_semicolons", 66, 15),
                ("non_camel_case_types", 69, 12),
                ("non_upper_case_globals", 70, 11),
                ("non_snake_case", 72, 8),
                ("non_shorthand_field_patterns", 73, 20),
                ("unused_parens", 74, 8),
                ("unused_braces", 75, 8),
                ("unused_labels", 76, 5),
                ("unused_doc_comments", 77, 5),
                ("path_statements", 79, 5),
                ("dropping_references", 87, 5),
                ("forgetting_copy_types", 88, 5),
                ("forgetting_references", 89, 5),
                ("unused_must_use", 90, 5),
                ("unused_allocation", 94, 5),
                ("unreachable_code", 99, 5),
                ("unused_mut", 103, 9),
                ("irrefutable_let_patterns", 104, 8),
                ("unused_comparisons", 105, 13),
                ("for_loops_over_fallibles", 106, 17),
                ("double_negations", 109, 34),
                ("async_fn_in_trait", 112, 5),
                ("missing_abi", 115, 5),
                ("deprecated_where_clause_location", 122, 19),
                ("drop_bounds", 125, 19),
                ("dyn_drop", 127, 24),
                ("invalid_nan_comparisons", 130, 5),
                ("unfulfilled_lint_expectations", 47, 10),
            ]
        ]
        require_rustc_only(reference, reference[:-1])
        for bad in (reference, reference[:-2], reference[:-1] + reference[:1]):
            with self.assertRaises(ValueError):
                require_rustc_only(reference, bad)
        block = Site("clippy::blocks_in_conditions", "main.rs", 75, 8)
        names = {item.lint for item in reference} | {block.lint}
        paired = [*reference, block]
        require_live_controls(paired, paired, names)
        moved = Site(block.lint, block.path, block.line, block.column + 1)
        for change, sites in (("missing", []), ("moved", [moved]), ("repeated", [block, block])):
            changed = [*reference, *sites]
            with self.subTest(change=change, side="Whippy"), self.assertRaises(ValueError):
                require_live_controls(paired, changed, names)
            with self.subTest(change=change, side="driver"), self.assertRaises(ValueError):
                require_live_controls(changed, paired, names)
        reference = paired
        for index, site in enumerate(reference):
            with self.assertRaises(ValueError):
                require_live_controls(reference, reference + [site], names)
            moved = Site(site.lint, site.path, site.line, site.column + 1)
            shifted = reference[:index] + [moved] + reference[index + 1:]
            with self.subTest(site=site, change="shift"), self.assertRaises(ValueError):
                require_live_controls(reference, shifted, names)
            with self.assertRaises(ValueError):
                require_live_controls(shifted, reference, names)
            missing = reference[:index] + reference[index + 1:]
            with self.subTest(site=site), self.assertRaises(ValueError):
                require_live_controls(missing, reference, names)
            with self.assertRaises(ValueError):
                require_live_controls(reference, reference, names - {site.lint})
            with self.assertRaises(ValueError):
                require_live_controls(reference, reference + [site], names)
            with self.assertRaises(ValueError):
                require_live_controls(reference, missing, names)
        for must_match in names:
            with self.assertRaises(ValueError):
                require_live_controls(reference,
                                          [s for s in reference if s.lint != must_match], names)
