"""Keep each registered lint in a checked verification population."""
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
