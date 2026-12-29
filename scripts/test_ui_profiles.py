"""Check selected UI profile orchestration and denied-warning controls."""
from collections import Counter
import json
import unittest

from oracle import Site
from ui_profiles import Profile, Scan, run_profiles, verify_denied


def report(diagnostics):
    return {
        "outcome": "findings" if diagnostics else "clean",
        "coverage": [{"name": "clippy::example"}],
        "diagnostics": diagnostics,
    }


def scan_result(diagnostics, status):
    return Scan(status, json.dumps(report(diagnostics)).encode())


class SelectedProfiles(unittest.TestCase):
    def test_both_profiles_share_setup_but_keep_three_scans(self):
        setup = []
        calls = []
        warning = {"code": "clippy::example", "path": "src/lib.rs", "line": 2,
                   "column": 5, "severity": "warning"}
        error = dict(warning, severity="error")
        outputs = {
            (Profile.NATIVE, False): scan_result([warning], 0),
            (Profile.CLIPPY, False): scan_result([warning], 0),
            (Profile.CLIPPY, True): scan_result([error], 1),
        }

        def prepare(workspace):
            setup.append(workspace)

        def scan(workspace, profile, denied):
            calls.append((workspace, profile, denied))
            return outputs[(profile, denied)]

        actual = run_profiles("prepared", (Profile.NATIVE, Profile.CLIPPY), prepare, scan)

        self.assertEqual(setup, ["prepared"])
        self.assertEqual(calls, [
            ("prepared", Profile.NATIVE, False),
            ("prepared", Profile.CLIPPY, False),
            ("prepared", Profile.CLIPPY, True),
        ])
        self.assertEqual(actual, {Profile.NATIVE: outputs[(Profile.NATIVE, False)],
                                  Profile.CLIPPY: outputs[(Profile.CLIPPY, False)]})

    def test_single_profile_modes_keep_their_scan_scope(self):
        warning = {"code": "clippy::example", "path": "src/lib.rs", "line": 2,
                   "column": 5, "severity": "warning"}
        error = dict(warning, severity="error")
        outputs = {
            (Profile.NATIVE, False): scan_result([], 0),
            (Profile.CLIPPY, False): scan_result([warning], 0),
            (Profile.CLIPPY, True): scan_result([error], 1),
        }
        for profiles, wanted in (
            ((Profile.NATIVE,), [(Profile.NATIVE, False)]),
            ((Profile.CLIPPY,), [(Profile.CLIPPY, False), (Profile.CLIPPY, True)]),
        ):
            calls = []
            actual = run_profiles(
                "prepared", profiles, lambda _: None,
                lambda workspace, profile, denied: calls.append((profile, denied))
                or outputs[(profile, denied)],
            )
            self.assertEqual(calls, wanted)
            self.assertEqual(set(actual), set(profiles))

    def test_denied_scan_rejects_changed_primary_sites(self):
        warning = {"code": "clippy::example", "path": "src/lib.rs", "line": 2,
                   "column": 5, "severity": "warning"}
        shifted = dict(warning, line=3, severity="error")
        with self.assertRaisesRegex(ValueError, "diagnostic sites"):
            verify_denied(scan_result([warning], 0), scan_result([shifted], 1))

    def test_denied_scan_rejects_wrong_severity_or_status(self):
        warning = {"code": "clippy::example", "path": "src/lib.rs", "line": 2,
                   "column": 5, "severity": "warning"}
        with self.assertRaisesRegex(ValueError, "error level"):
            verify_denied(scan_result([warning], 0), scan_result([warning], 1))
        with self.assertRaisesRegex(ValueError, "expected all Clippy sites"):
            verify_denied(scan_result([warning], 0), scan_result([], 0))


if __name__ == "__main__":
    unittest.main()
