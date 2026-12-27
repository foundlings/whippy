"""Check the published license choice across all workspace members."""
from pathlib import Path
import tomllib
import unittest


class Licensing(unittest.TestCase):
    def test_workspace(self):
        workspace = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]
        self.assertEqual(workspace["package"]["license"], "MIT OR Apache-2.0")
        self.assertIn("crates/whippy", workspace["members"])
        for member in workspace["members"]:
            package = tomllib.loads((Path(member) / "Cargo.toml").read_text())["package"]
            self.assertEqual(package["license"], {"workspace": True}, member)
        self.assertIn("Permission is hereby granted", Path("LICENSE-MIT").read_text())
        self.assertIn("Apache License", Path("LICENSE-APACHE").read_text())
