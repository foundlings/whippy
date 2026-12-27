import os
import subprocess
import tempfile
import tomllib
import unittest
from pathlib import Path
from ui_workspace import prepare
from ui_cases import read_cases


class Workspace(unittest.TestCase):
    def test_only_configured_packages_receive_locked_external_dependencies(self):
        with tempfile.TemporaryDirectory(dir="scratch") as directory:
            root = Path(directory)
            prepare(root)
            manifests = {path.parent.name: tomllib.loads(path.read_text())
                         for path in root.glob("ui*/**/Cargo.toml")}
            external = {key: set(value["dependencies"]) for key, value in manifests.items()
                        if value.get("dependencies")}
            self.assertEqual(external, {
                "toml_disallowed_methods": {"futures", "regex"},
                "toml_disallowed_types": {"proc-macro2", "quote", "syn"},
            })
            types = manifests["toml_disallowed_types"]["dependencies"]
            self.assertIn("full", types["syn"]["features"])
            lock = root / "Cargo.lock"
            self.assertEqual(lock.read_bytes(), Path("corpus/control/ui-Cargo.lock").read_bytes())
            command = ["cargo", "fetch", "--locked", "--offline"]
            env = dict(os.environ, CARGO_NET_OFFLINE="true")
            subprocess.run(command, cwd=root, env=env, check=True)
            lock.write_text("version = 4\n")
            stale = subprocess.run(command, cwd=root, env=env, capture_output=True)
            self.assertNotEqual(stale.returncode, 0)
            self.assertIn(b"--locked", stale.stderr)
            self.assertFalse((root / "target").exists())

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
