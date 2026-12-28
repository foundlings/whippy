"""Read back compiler checks and many-to-many group memberships independently."""
from collections import Counter, defaultdict
from pathlib import Path
import subprocess
import unittest

from clippy_catalog import registry
from rustc_catalog import catalog, check_fresh


class CompilerCatalog(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.version = subprocess.check_output(["rustc", "-V"], text=True).strip()
        cls.help = subprocess.check_output(["rustc", "-W", "help"], text=True)
        cls.driver = subprocess.check_output(["clippy-driver", "-W", "help"], text=True)
        cls.coverage = registry(Path("docs/lint-status.md").read_text())

    def render(self, version=None, help_text=None, driver=None, coverage=None):
        return catalog(version or self.version, help_text or self.help, driver or self.driver,
                       coverage or self.coverage)

    def test_independent_check_and_group_counts(self):
        levels, groups = {}, defaultdict(set)
        names = set()
        for line in self.help.splitlines():
            parts = line.split(None, 2)
            if len(parts) < 2:
                continue
            if parts[1] in {"allow", "warn", "deny"}:
                self.assertNotIn(parts[0], levels)
                levels[parts[0]] = parts[1]
            elif parts[0] != "warnings" and parts[1].rstrip(",") in levels:
                self.assertNotIn(parts[0], names)
                names.add(parts[0])
                for member in line.split(None, 1)[1].split(", "):
                    groups[member].add(parts[0])
        self.assertEqual(Counter(levels.values()), {"allow": 62, "warn": 140, "deny": 50})
        self.assertEqual(len(names), 12)
        self.assertEqual(sum(map(len, groups.values())), 106)
        table = self.render()
        self.assertIn("13 groups", table)
        self.assertIn("dynamic", table)
        actual, statuses = {}, Counter()
        for row in table.splitlines():
            if not row.startswith("| `"):
                continue
            name, default, members, status = row.strip("| ").split(" | ")
            key = name.strip("`").replace("_", "-")
            self.assertNotIn(key, actual)
            actual[key] = default
            self.assertEqual(set(members.split(", ")) if members != "none" else set(), groups[key])
            self.assertEqual(status, self.coverage.get(key.replace("-", "_"), "untracked"))
            statuses[status] += 1
        self.assertEqual(levels, actual)
        self.assertEqual(sum(statuses.values()), 252)
        self.assertEqual(statuses["untracked"], 252 - sum(
            not key.startswith("clippy::") for key in self.coverage))

    def test_malformed_rows_versions_and_groups(self):
        lint = next(line for line in self.help.splitlines()
                    if line.strip().startswith("unsafe-code "))
        group = next(line for line in self.help.splitlines()
                     if line.strip().startswith("unused "))
        warnings = next(line for line in self.help.splitlines()
                        if "all lints that are set to issue warnings" in line)
        for before, after in [(lint, ""), (lint, lint + "\n" + lint), (lint, "broken"),
                              (lint, lint.replace("allow", "warn")), (group, group + ", mystery"),
                              (group, group + ", unused-imports"), (group, group + "\n" + group),
                              (group, ""), (warnings, "warnings  unsafe-code")]:
            with self.subTest(after=after[:45]), self.assertRaises(ValueError):
                self.render(help_text=self.help.replace(before, after),
                            driver=self.driver.replace(before, after))
        with self.assertRaises(ValueError):
            self.render(driver=self.driver.replace(lint, ""))
        with self.assertRaises(ValueError):
            self.render(version="other compiler")
        with self.assertRaises(ValueError):
            self.render(coverage=dict(self.coverage, unknown_regression="partial"))
        actual = self.render()
        check_fresh(actual, actual)
        with self.assertRaises(ValueError):
            check_fresh(actual, actual + "stale")
