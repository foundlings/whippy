"""Exercise cache-check directory ownership without running a compiler."""
import contextlib
import io
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parent


class CacheDirectories(unittest.TestCase):
    def test_cache_commands(self):
        for name, prefix in (("check-cache", "reuse."), ("check-cache-matrix", "cache-matrix.")):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as temp, contextlib.chdir(temp):
                sibling = Path("scratch", prefix + "other")
                sibling.mkdir(parents=True)
                marker = sibling / "marker"
                marker.write_text("untouched")
                with patch("subprocess.run", side_effect=AssertionError("unexpected subprocess")):
                    module = runpy.run_path(str(SCRIPTS / f"{name}.py"))
                    self.assertEqual(set(sibling.parent.iterdir()), {sibling})
                    for keep in (False, True):
                        for fail in (False, True):
                            with self.subTest(keep=keep, fail=fail):
                                self.exercise(module["main"], prefix, keep, fail)
                                self.assertEqual(marker.read_text(), "untouched")
                                self.assertEqual(set(sibling.parent.iterdir()), {sibling})

    def exercise(self, main, prefix, keep, fail):
        roots = []

        def simulate(root):
            self.assertEqual(root.parent, Path("scratch").resolve())
            self.assertTrue(root.name.startswith(prefix))
            roots.append(root)
            (root / "evidence").write_text("saved")
            if fail:
                raise RuntimeError("injected failure")

        output = io.StringIO()
        with patch.dict(main.__globals__, run_checks=simulate), contextlib.redirect_stdout(output):
            with self.assertRaisesRegex(RuntimeError, "injected failure") if fail else contextlib.nullcontext():
                main(["--keep-replay"] if keep else [])
        root, = roots
        self.assertEqual(root.exists(), keep)
        if keep:
            self.assertIn(str(root), output.getvalue().splitlines())
            evidence = root / "evidence"
            self.assertEqual(evidence.read_text(), "saved")
            evidence.unlink()
            root.rmdir()
