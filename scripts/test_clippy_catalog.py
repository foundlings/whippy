"""Independent readback of the pinned driver and mutation controls for the catalog."""
from collections import Counter, defaultdict
from pathlib import Path
import subprocess
import unittest

from clippy_catalog import catalog, check_fresh, registry


class Catalog(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.version = subprocess.check_output(["clippy-driver", "-V"], text=True).strip()
        cls.help = subprocess.check_output(["clippy-driver", "-W", "help"], text=True)
        cls.coverage = registry(Path("docs/lint-status.md").read_text())

    def render(self, text):
        return catalog(self.version, text, self.coverage)

    def test_round_trip(self):
        # Read by leading column, independently of the generator's section parser.
        expected = {}
        groups = defaultdict(set)
        for line in self.help.splitlines():
            if not line.lstrip().startswith("clippy::"):
                continue
            name, rest = line.split(None, 1)
            if rest.startswith("clippy::"):
                for member in rest.split(", "):
                    groups[member].add(name)
            else:
                self.assertNotIn(name, expected)
                expected[name] = rest.split()[0]
        self.assertEqual(Counter(expected.values()), {"allow": 337, "warn": 428, "deny": 67})
        self.assertEqual(set(expected), set(groups))
        rows = {}
        for line in self.render(self.help).splitlines():
            if line.startswith("| `clippy::"):
                name, level, memberships, status = line.strip("| ").split(" | ")
                key = name.strip("`").replace("_", "-")
                self.assertNotIn(key, rows)
                rows[key] = level
                self.assertEqual(set(memberships.split(", ")), groups[key])
                self.assertEqual(status, self.coverage.get(key.replace("-", "_"), "untracked"))
        self.assertEqual(expected, rows)

    def test_bad_driver(self):
        row = next(line for line in self.help.splitlines()
                   if line.lstrip().startswith("clippy::unwrap-used "))
        group = next(line for line in self.help.splitlines()
                     if line.lstrip().startswith("clippy::restriction "))
        for original, mutation in [(row, ""), (row, row + "\n" + row), (row, "garbled"),
                                   (row, row.replace("allow", "deny")),
                                   (group, group + ", clippy::invented"),
                                   (group, group + ", clippy::unwrap-used")]:
            with self.subTest(mutation=mutation[-40:]), self.assertRaises(ValueError):
                self.render(self.help.replace(original, mutation))
        with self.assertRaises(ValueError):
            catalog("other release", self.help, self.coverage)

    def test_join_and_freshness(self):
        actual = self.render(self.help)
        check_fresh(actual, actual)
        with self.assertRaises(ValueError):
            check_fresh(actual, actual + "stale")
        with self.assertRaises(ValueError):
            catalog(self.version, self.help, dict(self.coverage, missing_control="partial"))
        with self.assertRaises(ValueError):
            catalog(self.version, self.help, {**self.coverage, "clippy::missing_control": "partial"})
