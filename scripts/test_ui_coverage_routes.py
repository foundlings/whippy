"""Keep each registered lint in a checked verification population."""
import json
import shlex
from pathlib import Path
import unittest

from ui_coverage_routes import coverage_routes


class CoverageRoutes(unittest.TestCase):
    def setUp(self):
        self.selected = {"clippy::selected"}
        self.ordinary = {"clippy::ordinary", *self.selected}
        self.control = Path("scripts/check-example.py")
        self.controls = {"clippy::control": self.control}
        self.registered = self.ordinary | self.controls.keys()

    def routes(self, registered, scheduled):
        return coverage_routes(registered, self.selected, self.ordinary,
                               self.controls, scheduled)

    def test_routes_are_disjoint(self):
        actual = self.routes(self.registered, {self.control})
        self.assertEqual(actual.selected, self.selected)
        self.assertEqual(actual.ordinary, {"clippy::ordinary"})
        self.assertEqual(actual.independent, self.controls)

    def test_uncovered_registration_fails(self):
        with self.assertRaisesRegex(ValueError, "missing verification route"):
            self.routes(self.registered | {"clippy::uncovered"}, {self.control})

    def test_control_removed_from_gate_fails(self):
        with self.assertRaisesRegex(ValueError, "control is outside the combined gate"):
            self.routes(self.registered, set())

    def test_stale_control_fails(self):
        with self.assertRaisesRegex(ValueError, "stale independent control"):
            self.routes(self.ordinary, {self.control})

    def test_independent_scripts_are_scheduled_once(self):
        entries = json.loads(Path("corpus/control/ui-independent-controls.json").read_text())
        gate = Path("scripts/gate.sh").read_text()
        _, boundary, combined = gate.partition("rust_checks --clippy --workspace")
        self.assertTrue(boundary)
        commands = [shlex.split(line, comments=True) for line in combined.splitlines()]
        for script in {path for _, path in entries}:
            with self.subTest(script=script):
                self.assertEqual(commands.count(["nice", "-n", "15", "python3", script]), 1)
