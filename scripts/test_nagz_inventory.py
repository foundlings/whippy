"""Original miniature documentation and process outputs for the inventory reader."""
import unittest

from nagz_inventory import documented, recognition


SAMPLE = """## Use
nagz [root] --force-warn example
nagz [root] --threads 2
### Last fixtures run

| lint | count |
| --- | --- |
| `clippy::unwrap_used` | 1 |
| `unsafe_code` | 0 |
| **all** | 1 |
"""


class Inventory(unittest.TestCase):
    def test_names_and_options(self):
        self.assertEqual(documented(SAMPLE),
                         ({"clippy::unwrap_used", "unsafe_code"}, {"--force-warn", "--threads"}))

    def test_invalid_rows(self):
        for text, error in [
            (SAMPLE.replace("unwrap_used", "example"), "positive"),
            (SAMPLE.replace("--force-warn", "--cache"), "positive"),
            (SAMPLE.replace("unsafe_code", "clippy::unwrap_used"), "duplicate"),
            (SAMPLE.replace("--threads", "--unclassified"), "unclassified"),
            (SAMPLE.replace("`unsafe_code`", "broken"), "malformed"),
        ]:
            with self.subTest(error=error), self.assertRaisesRegex(ValueError, error):
                documented(text)

    def test_errors_are_not_negative_evidence(self):
        self.assertTrue(recognition("foo", 0, "files=1 cache_hits=0 findings=0"))
        self.assertFalse(recognition("foo", 2, "nagz: -W foo: not a lint nagz ports, nor a group"))
        for code, output in [(0, ""), (2, "no root"), (4, "missing input")]:
            with self.assertRaises(ValueError):
                recognition("foo", code, output)

    def test_warning_selector_is_not_a_concrete_lint(self):
        from nagz_inventory import candidates
        names, groups = candidates()
        self.assertIn("warnings", groups)
        self.assertIn("clippy::macro_use_imports", names)
        self.assertIn("unsafe_code", names)
        self.assertEqual(names & groups, set())
