from pathlib import Path
import unittest
from live import reference


class Live(unittest.TestCase):
    def test_live_controls(self):
        sites = reference(Path("corpus/control/main.rs"))
        modules = reference(Path("corpus/control/special-module/main.rs"))
        editions = reference(Path("corpus/control/compiler-editions/main.rs"), edition=2018)
        names = {s.lint for s in [*sites, *modules, *editions]}
        required = {line.split("`")[1] for line in Path("docs/lint-status.md").read_text().splitlines()
                    if line.startswith("| `") and "::" not in line}
        required.update({"clippy::unwrap_used", "clippy::expect_used", "clippy::as_conversions",
                         "clippy::print_stdout", "clippy::print_stderr", "clippy::panic"})
        self.assertEqual(required - names, set())
        self.assertEqual(sum(s.lint == "clippy::unwrap_used" for s in sites), 1)
        self.assertEqual(sum(s.lint == "unfulfilled_lint_expectations" for s in sites), 2)


if __name__ == "__main__":
    unittest.main()
