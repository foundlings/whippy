"""Exercise replay lifetimes without a compiler, a worker or any subprocess."""
from contextlib import chdir, nullcontext, redirect_stdout
from io import StringIO
import json
import os
from pathlib import Path
import runpy
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import oracle
import scan_ui
from ui_cases import read_cases
from ui_profiles import compatible_only

SELECTED = Path(__file__).with_name("compare-ui.py").resolve()


class ReplayCleanup(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cases = read_cases()
        cls.baseline = oracle.UI_BASELINE.resolve()

    def ordinary(self, fail):
        def scan(paths, root, binary):
            (root / "staged").mkdir()
            if fail:
                raise RuntimeError("scanner stopped")
            yield {"control": True}

        with (patch.object(scan_ui, "references", return_value=self.cases[:1]),
              patch.object(scan_ui, "INDEX"),
              patch.object(scan_ui, "decode"),
              patch.object(scan_ui, "verify"),
              patch.object(scan_ui, "isolate_auxiliary", side_effect=lambda cache, paths: [paths]),
              patch.object(scan_ui, "scanner_pair", return_value=nullcontext(("stub", {}))),
              patch.object(scan_ui, "scan", scan),
              patch.object(scan_ui, "compare", return_value=SimpleNamespace())):
            scan_ui.main()

    def selected(self, fail):
        report = dict(scope="control", outcome="clean", configuration_gaps=[],
                      coverage=[dict(name=name) for name in sorted({s.lint for s in self.cases})])

        calls = []
        targets = set()

        def run(command, **kwargs):
            if command[0] == "python3":
                calls.append("verify")
                return
            self.assertEqual(kwargs["env"]["WHIPPY_CACHE_DIR"], "")
            targets.add(kwargs["env"]["CARGO_TARGET_DIR"])
            calls.append(command[3:])
            denied = "-Dwarnings" in command
            if not denied:
                (command[1] / "staged").mkdir(exist_ok=True)
            if fail:
                raise RuntimeError("scanner stopped")
            sites = [oracle.Site("clippy::unwrap_used", "ui/example.rs", 1, 1)]
            if "--compat=clippy" in command:
                sites.extend(compatible_only().elements())
            body = dict(report, diagnostics=[
                dict(code=site.lint, path=site.path, line=site.line, column=site.column,
                     severity="error" if denied else "warning") for site in sites])
            return SimpleNamespace(returncode=int(denied), stdout=json.dumps(body).encode())

        with (patch("subprocess.run", run),
              patch("ui_workspace.prepare") as prepare, patch("ui_workspace.check_output") as checked,
              patch("ui_cases.read_cases", return_value=self.cases),
              patch("replay_binaries.scanner_pair", return_value=nullcontext(("stub", {}))),
              patch("oracle.observations", return_value=self.cases),
              patch("oracle.UI_BASELINE", self.baseline),
              patch("scan_ui.references", return_value=[]),
              patch("ui_coverage_routes.load_routes")):
            runpy.run_path(str(SELECTED), run_name="__main__")
            prepare.assert_called_once()
            if "--both" in sys.argv:
                self.assertEqual(calls, ["verify", [], ["--compat=clippy"],
                                         ["--compat=clippy", "-Dwarnings"]])
                self.assertEqual(len(targets), 3)
                self.assertEqual(checked.call_count, 3)

    def exercise(self, command, prefix, args, report):
        for keep in (False, True):
            for fail in (False, True):
                argv = ["replay", *args, *(["--keep-replay"] if keep else [])]
                with (self.subTest(keep=keep, fail=fail),
                      tempfile.TemporaryDirectory() as temp, chdir(temp),
                      patch.object(sys, "argv", argv), patch.dict(os.environ),
                      redirect_stdout(StringIO()) as output,
                      patch("subprocess.Popen", side_effect=AssertionError("unexpected process"))):
                    scratch = Path("scratch")
                    sentinel = scratch / (prefix + ".existing")
                    sentinel.mkdir(parents=True)
                    (sentinel / "keep").write_text("unrelated")
                    with self.assertRaisesRegex(RuntimeError, "scanner stopped") if fail else nullcontext():
                        command(fail)
                    self.assertEqual((sentinel / "keep").read_text(), "unrelated")
                    remaining = set(scratch.iterdir()) - {sentinel}
                    self.assertEqual(len(remaining), int(keep))
                    if keep:
                        folder, = remaining
                        self.assertIn(str(folder.resolve()), output.getvalue().splitlines())
                        self.assertTrue((folder / "staged").is_dir())
                        if not fail:
                            self.assertTrue((folder / report).read_bytes())

    def test_ordinary(self):
        self.exercise(self.ordinary, "scan", ["--scan"], "observed.jsonl")

    def test_selected(self):
        self.exercise(self.selected, "ui", [], "comparison.json")


    def test_selected_clippy(self):
        self.exercise(self.selected, "ui", ["--compat", "clippy"], "denied.json")

    def test_both_profiles(self):
        self.exercise(self.selected, "ui", ["--both"], "clippy/denied.json")

    def test_baseline_is_native_only(self):
        with tempfile.TemporaryDirectory() as temp, chdir(temp), patch.dict(os.environ):
            Path("scratch").mkdir()
            for args in (["--both"], ["--compat", "clippy"]):
                with (patch.object(sys, "argv", ["replay", *args, "--write-baseline", "candidate"]),
                      redirect_stdout(StringIO()), patch("sys.stderr", new_callable=StringIO),
                      self.assertRaises(SystemExit) as stopped):
                    self.selected(False)
                self.assertEqual(stopped.exception.code, 2)
                self.assertFalse(Path("candidate").exists())
            with (patch.object(sys, "argv", ["replay", "--write-baseline", "candidate"]),
                  redirect_stdout(StringIO())):
                self.selected(False)
                self.assertTrue(json.loads(Path("candidate").read_text()))
                with self.assertRaises(FileExistsError):
                    self.selected(False)

    def test_saved_check_cannot_claim_a_kept_replay(self):
        with (patch.object(sys, "argv", ["scan_ui", "--check", "--keep-replay"]),
              patch("sys.stderr", new_callable=StringIO) as errors,
              self.assertRaises(SystemExit) as stopped):
            scan_ui.main()
        self.assertEqual(stopped.exception.code, 2)
        self.assertIn("creates no replay", errors.getvalue())
