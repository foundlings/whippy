"""Check selected UI profile orchestration and denied-warning controls."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from ui_profiles import Profile, ProfileRun, Scan, run_profiles, scan_workspace, verify_denied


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
            (Profile.NATIVE, False): scan_result([dict(warning, line=4)], 0),
            (Profile.CLIPPY, False): scan_result([warning], 0),
            (Profile.CLIPPY, True): scan_result([error], 1),
        }

        def prepare(workspace):
            setup.append(workspace)

        def scan(workspace, profile, denied):
            calls.append((workspace, profile, denied))
            return outputs[(profile, denied)]

        actual = dict(run_profiles("prepared", (Profile.NATIVE, Profile.CLIPPY), prepare, scan))

        self.assertEqual(setup, ["prepared"])
        self.assertEqual(calls, [
            ("prepared", Profile.NATIVE, False),
            ("prepared", Profile.CLIPPY, False),
            ("prepared", Profile.CLIPPY, True),
        ])
        self.assertEqual(actual, {
            Profile.NATIVE: ProfileRun(outputs[(Profile.NATIVE, False)], None),
            Profile.CLIPPY: ProfileRun(outputs[(Profile.CLIPPY, False)],
                                       outputs[(Profile.CLIPPY, True)]),
        })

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
            actual = dict(run_profiles(
                "prepared", profiles, lambda _: None,
                lambda workspace, profile, denied: calls.append((profile, denied))
                or outputs[(profile, denied)],
            ))
            self.assertEqual(calls, wanted)
            self.assertEqual(set(actual), set(profiles))

    def test_setup_failure_stops_before_any_scan(self):
        calls = []

        def fail_setup(_workspace):
            raise ValueError("corpus setup failed")

        with self.assertRaisesRegex(ValueError, "corpus setup failed"):
            list(run_profiles(
                "prepared", (Profile.NATIVE, Profile.CLIPPY), fail_setup,
                lambda *args: calls.append(args),
            ))
        self.assertEqual(calls, [])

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

    def test_each_scan_uses_a_separate_metadata_output_directory(self):
        directories = []
        commands = []

        def invoke(command, *, env, stdout, check):
            directories.append(Path(env["CARGO_TARGET_DIR"]))
            commands.append(command)
            self.assertIs(stdout, subprocess.PIPE)
            self.assertFalse(check)
            return SimpleNamespace(returncode=0, stdout=b"{}")

        with tempfile.TemporaryDirectory() as directory:
            with tempfile.TemporaryDirectory() as output_parent:
                with patch("ui_profiles.subprocess.run", side_effect=invoke):
                    scan_workspace(Path(directory), Profile.NATIVE, False, Path(output_parent))
                    scan_workspace(Path(directory), Profile.CLIPPY, False, Path(output_parent))
                    scan_workspace(Path(directory), Profile.CLIPPY, True, Path(output_parent))

        self.assertEqual(len(directories), 3)
        self.assertEqual(len(set(directories)), 3)
        self.assertEqual([command[2:] for command in commands], [
            ["--message-format=json"],
            ["--message-format=json", "--compat=clippy"],
            ["--message-format=json", "--compat=clippy", "-Dwarnings"],
        ])

    def test_both_profiles_reject_a_native_only_baseline_write(self):
        result = subprocess.run(
            [sys.executable, "scripts/compare-ui.py", "--both", "--write-baseline",
             "scratch/candidate-ui-matches.json"],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 2)
        self.assertIn("--both cannot write a native-only baseline", result.stderr)


if __name__ == "__main__":
    unittest.main()
