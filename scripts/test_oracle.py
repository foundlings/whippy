import unittest
from collections import Counter
from oracle import LOG, Site, compare, parse


class Oracle(unittest.TestCase):
    def test_reference_log_contains_positive_controls_and_accounts_for_every_error(self):
        text = LOG.read_text()
        evidence = parse(text)
        self.assertIn(Site("clippy::needless_pass_by_value", "src/input.rs",
                           4, 8), evidence.findings)
        self.assertIn(Site("clippy::needless_update",
                           "src/update.rs",
                           7, 10), evidence.findings)
        self.assertGreater(evidence.compiler["E0062"], 0)
        self.assertGreater(evidence.summaries, 0)
        self.assertEqual(sum(line.startswith("error") for line in text.splitlines()),
                         len(evidence.findings) + evidence.compiler.total() + evidence.summaries)
        self.assertGreater(max(Counter(evidence.findings).values()), 1)

    def test_every_log_lint_has_a_generated_status(self):
        from pathlib import Path
        from oracle import pinned
        table = Path("docs/lint-status.md").read_text()
        names = {line.split("`")[1] for line in table.splitlines() if line.startswith("| `")}
        self.assertIn("clippy::unwrap_used", names)
        self.assertEqual({site.lint for site in pinned().findings} - names, set())

    def test_unknown_errors_and_missing_spans_fail(self):
        for message in ["error: unknown\n --> src/a.rs:1:3", "error: this lint expectation is unfulfilled",
                        "error: could not compile unusual message"]:
            with self.subTest(message=message), self.assertRaises(ValueError):
                parse(message)

    def test_primary_location_wins_and_repeated_unnamed_lints_survive(self):
        evidence = parse("""error: function `f` is never used
  --> src/a.rs:1:4
  --> src/b.rs:3:1
  = note: `-D dead-code` implied by `-D warnings`

error: function `g` is never used
  --> src/a.rs:9:4
""")
        self.assertEqual(evidence.findings, [Site("dead_code", "src/a.rs", line, 4)
                                             for line in (1, 9)])

    def test_whippy_observations_require_real_lint_codes_and_complete_locations(self):
        from oracle import observations
        report = {"outcome": "findings", "coverage": [{"name": "dead_code"}],
                  "diagnostics": [{"code": "dead_code", "path": "src/lib.rs",
                                   "line": 4, "column": 2}]}
        self.assertEqual(observations(report), [Site("dead_code", "src/lib.rs", 4, 2)])
        for diagnostic in [{"code": "parse"}, {"code": "dead_code"},
                           {"code": "dead_code", "path": "src/lib.rs", "line": 4, "column": 0}]:
            with self.subTest(diagnostic=diagnostic), self.assertRaises(ValueError):
                observations(dict(report, diagnostics=[diagnostic]))
        with self.assertRaises(ValueError):
            observations(dict(report, outcome="failed", diagnostics=[]))

    def test_multiplicity_wrong_column_and_absent_lints(self):
        site = Site("dead_code", "src/lib.rs", 1, 4)
        off = Site("dead_code", "src/lib.rs", 1, 5)
        self.assertEqual(compare([site, site], [site, off], ["unused_imports"]), {
            "dead_code": {"found": 1, "missed": 1, "false": 1},
            "unused_imports": {"found": 0, "missed": 0, "false": 0},
        })


if __name__ == "__main__":
    unittest.main()
