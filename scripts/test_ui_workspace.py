import tempfile
import unittest
from pathlib import Path
from ui_workspace import prepare
from ui_cases import read_cases


class Workspace(unittest.TestCase):
    def test_each_primary_location_has_one_original_source_and_its_settings(self):
        with tempfile.TemporaryDirectory(dir="scratch") as directory:
            root = Path(directory)
            prepare(root)
            self.assertTrue((root / "Cargo.toml").is_file())
            for site in read_cases():
                copied = root / site.path
                original = Path("corpus/clippy") / site.path
                self.assertEqual(copied.read_bytes(), original.read_bytes())
                if site.path.startswith("ui-toml/"):
                    self.assertEqual((copied.parent / "clippy.toml").read_bytes(),
                                     (original.parent / "clippy.toml").read_bytes())
            self.assertIn("test = false", (root / "ui/Cargo.toml").read_text())
            self.assertIn("test = true", (root / "ui-toml/panic/Cargo.toml").read_text())


if __name__ == "__main__":
    unittest.main()
