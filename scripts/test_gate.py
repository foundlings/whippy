"""Record gate commands without building crates, starting a worker or fetching inputs."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

GATE = Path(__file__).with_name("gate.sh").resolve()
SAVED = [
    "python3 scripts/clippy_suite.py --check",
    "python3 scripts/clippy_index.py --check",
    "python3 scripts/scan_ui.py --check",
]
FORMAT = "cargo fmt --all --check"
CLIPPY = "cargo clippy --locked --workspace --all-targets -- -D warnings"
TEST = "cargo test --locked --release --workspace --tests -- --test-threads=4"
STUB = """#!/bin/sh
set -eu
test "$CARGO_NET_OFFLINE" = true
printf '%s %s\\n' "${0##*/}" "$*" >> "$LOG"
if [ "$*" = "$FAIL_ON" ]; then exit 17; fi
"""


class DeveloperGate(unittest.TestCase):
    def commands(self, *args, status=0, fail_on=""):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp).resolve()
            log = base / "commands"
            log.touch()
            for command in ("cargo", "python3", "target/release/whippy"):
                binary = base / command
                binary.parent.mkdir(exist_ok=True, parents=True)
                binary.write_text(STUB)
                binary.chmod(0o755)
            (base / "docs").mkdir()
            (base / "docs/lint-status.md").touch()
            env = dict(os.environ, PATH=os.pathsep.join((str(base), os.environ["PATH"])),
                       WHIPPY_NAGZ="controlled", LOG=str(log), FAIL_ON=fail_on)
            result = subprocess.run(["sh", GATE, *args], cwd=base, env=env,
                                    text=True, capture_output=True, timeout=15)
            self.assertEqual(result.returncode, status, result.stderr)
            return log.read_text().splitlines()

    def test_edit_path_never_builds_tests_or_runs_drivers(self):
        self.assertEqual(self.commands(), [FORMAT, *SAVED])

    def test_focused_commands_are_independent(self):
        self.assertEqual(self.commands("--test"), [TEST])
        self.assertEqual(self.commands("--test", "whippy"),
                         [TEST.replace("--workspace", "-p whippy")])
        self.assertEqual(self.commands("--test", "whippy-levels"),
                         [TEST.replace("--workspace", "-p whippy-levels")])
        self.assertEqual(self.commands("--clippy"), [CLIPPY])
        self.assertEqual(self.commands("--clippy", "whippy"),
                         [CLIPPY.replace("--workspace", "-p whippy")])

    def test_rejects_unknown_inputs_before_running_commands(self):
        self.assertEqual(self.commands("--help"), [])
        for args in (("--other",), ("--full", "extra"), ("--test", "--all"),
                     ("--clippy", "a", "b"), ("--test", ""), ("--help", "more")):
            with self.subTest(args=args):
                self.assertEqual(self.commands(*args, status=2), [])

    def test_failures_stop_the_gate(self):
        self.assertEqual(self.commands(fail_on="fmt --all --check", status=17), [FORMAT])
        full = self.commands("--full", fail_on=CLIPPY.removeprefix("cargo "), status=17)
        self.assertEqual(full[-1], CLIPPY)
        self.assertNotIn(TEST, full)

    def test_full_validation_includes_controls_and_shared_build_once(self):
        full = self.commands("--full")
        for command in (FORMAT, *SAVED, CLIPPY, TEST,
                        "cargo build --locked --release -p whippy -p whippy-worker -p option-unwrap",
                        "whippy --lint-status", "python3 -m unittest discover -s scripts",
                        "python3 scripts/clippy_catalog.py --check",
                        "python3 scripts/rustc_catalog.py --check",
                        "python3 scripts/compare-nagz.py controlled --check",
                        "python3 scripts/compare-live.py",
                        "python3 scripts/compare-ui.py --both",
                        "python3 scripts/check-replay.py", "python3 scripts/check-database.py",
                        "python3 scripts/check-query-reuse.py"):
            self.assertEqual(full.count(command), 1, command)
        self.assertEqual(full.count("python3 scripts/compare-ui.py"), 0)
        self.assertEqual(full.count("python3 scripts/compare-ui.py --compat clippy"), 0)
        self.assertFalse(any("nextest" in command for command in full))
