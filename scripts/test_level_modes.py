"""Severity switches must reuse both semantic batches."""
import json
from pathlib import Path
import runpy
import unittest

from edit_observations import METRIC

verify_access = runpy.run_path(str(Path(__file__).with_name("check-levels.py")))["verify_access"]


def frame(mode, access):
    return METRIC + json.dumps(dict(mode=mode, access=access, packages=1, queries=1,
                                    questions=3, reused=3 if access == "hit" else 0)) + "\n"


class LevelModes(unittest.TestCase):
    def test_complete(self):
        for access in ("miss", "hit"):
            verify_access(frame("normal", access) + frame("test", access), access)

    def test_bad_batch(self):
        for first, second in (("normal", "test"), ("test", "normal")):
            one = frame(first, "hit")
            both = one + frame(second, "hit")
            for output in (one, both + one, one + frame(second, "miss")):
                with self.subTest(output=output), self.assertRaises(ValueError):
                    verify_access(output, "hit")
