import unittest

from capture_scores import score
from oracle import Site, observations


class Scores(unittest.TestCase):
    def test_same_candidate_separate_captures_and_exact_multiplicity(self):
        a = Site("dead_code", "src/a.rs", 1, 2)
        b = Site("dead_code", "src/b.rs", 1, 2)
        c = Site("dead_code", "src/c.rs", 1, 2)
        result = score([("one", [a, a]), ("two", [b, b, b])],
                       [a, a, a, b, c], ["dead_code"])
        self.assertEqual(result["logs"]["one"]["dead_code"], {"found": 2, "missed": 0, "false": 1})
        self.assertEqual(result["logs"]["two"]["dead_code"], {"found": 1, "missed": 2, "false": 0})
        self.assertEqual(result["outside"], [vars(c)])

    def test_parent_components_inside_the_workspace_preserve_matches(self):
        entry = {"code": "dead_code", "path": "src/tests/../../tests/it.rs", "line": 1, "column": 2}
        report = {"outcome": "findings", "coverage": [{"name": "dead_code"}], "diagnostics": [entry]}
        self.assertEqual(observations(report), [Site("dead_code", "tests/it.rs", 1, 2)])
        entry["path"] = "../escape.rs"
        with self.assertRaises(ValueError):
            observations(report)


if __name__ == "__main__":
    unittest.main()
