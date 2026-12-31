"""Mutation checks for independent selected profile receipts."""
from copy import deepcopy
import unittest

from ui_profiles import compatible_only, require_denied, require_profiles


class ProfileReceipts(unittest.TestCase):
    def setUp(self):
        row = dict(code="clippy::unwrap_used", path="ui/example.rs", line=1,
                   column=4, severity="warning")
        self.native = dict(scope={"units": 1}, outcome="findings",
                           coverage=[{"name": row["code"]}], diagnostics=[row])
        self.compat = deepcopy(self.native)
        self.compat["diagnostics"].extend(
            dict(code=s.lint, path=s.path, line=s.line, column=s.column, severity="warning")
            for s in compatible_only().elements())
        self.strict = deepcopy(self.compat)
        for finding in self.strict["diagnostics"]:
            finding["severity"] = "error"

    def test_expected(self):
        require_profiles(self.native, self.compat, {"selected"}, {"selected"})
        require_denied(self.compat, self.strict, 1)

    def test_profile_mutations(self):
        for index in (0, 1):
            for field, value in (("line", 2), ("severity", "error")):
                with self.subTest(index=index, field=field), self.assertRaises(ValueError):
                    reports = deepcopy([self.native, self.compat])
                    reports[index]["diagnostics"][0][field] = value
                    require_profiles(*reports, "selected", "selected")
            with self.subTest(route=index), self.assertRaises(ValueError):
                routes = ["selected", "selected"]
                routes[index] = "ordinary"
                require_profiles(self.native, self.compat, *routes)

    def test_denied_mutations(self):
        with self.assertRaises(ValueError):
            require_denied(self.compat, self.strict, 0)
        for field, value in (("outcome", "clean"), ("coverage", []), ("diagnostics", [])):
            with self.subTest(field=field), self.assertRaises(ValueError):
                require_denied(self.compat, dict(self.strict, **{field: value}), 1)
        for field, value in (("severity", "warning"), ("line", 99)):
            with self.subTest(field=field), self.assertRaises(ValueError):
                changed = deepcopy(self.strict)
                changed["diagnostics"][0][field] = value
                require_denied(self.compat, changed, 1)
