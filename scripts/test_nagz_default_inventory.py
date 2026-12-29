"""Exercise the generated eligibility gate with matching and drifting inputs."""
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class DefaultInventoryTests(unittest.TestCase):
    def test_detects_changed_eligible_name(self):
        script = Path(__file__).with_name("check-nagz-default-inventory.py").resolve()
        repository = script.parent.parent
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for relative in ("docs/nagz-inventory.md", "crates/whippy/src/nagz_default_eligible.rs"):
                target = root / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes((repository / relative).read_bytes())
            command = [sys.executable, script]
            subprocess.run(command, cwd=root, check=True)
            names = root / "crates/whippy/src/nagz_default_eligible.rs"
            original = names.read_text()
            self.assertIn('"unsafe_code"', original)
            names.write_text(original.replace('"unsafe_code"', '"unknown_lints"', 1))
            result = subprocess.run(command, cwd=root, capture_output=True, text=True, check=False)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("eligibility drifted", result.stderr)
