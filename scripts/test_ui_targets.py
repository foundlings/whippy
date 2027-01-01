"""Exercise test cfg selection through both disposable workspace writers."""
import json
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch

import ui_scan
import ui_workspace


class TestCfgTargets(unittest.TestCase):
    def test_only_explicit_test_modes_activate_test_items(self):
        tests = {
            "separate.rs": "//@compile-flags: --cfg test",
            "equals.rs": "//@ compile-flags: --cfg=test",
            "harness.rs": "//@compile-flags: --test -D warnings",
            "attribute.rs": "#[test]",
        }
        bins = {
            "other.rs": "//@compile-flags: --cfg other",
            "suffix.rs": "//@compile-flags: --cfg test_support",
            "string.rs": 'const FLAGS: &str = "//@compile-flags: --cfg test";',
            "value.rs": '//@compile-flags: --cfg feature="test"',
        }
        with tempfile.TemporaryDirectory() as directory:
            source, broad, workspace = (Path(directory) / name for name in ("source", "broad", "workspace"))
            (source / "ui").mkdir(parents=True)
            broad.mkdir()
            workspace.mkdir()
            files = []
            for name, prefix in (tests | bins).items():
                files.append(f"ui/{name}")
                (source / files[-1]).write_text(prefix + "\nfn main() {}\n")
            (source / "blobs.json").write_text(json.dumps(files))
            ui_scan.prepare(source, broad, files)
            with patch.object(ui_workspace, "ROOT", source):
                ui_workspace.prepare(workspace)
            for manifest in (broad / "Cargo.toml", workspace / "ui/Cargo.toml"):
                data = tomllib.loads(manifest.read_text())
                for kind, wanted in (("test", tests), ("bin", bins)):
                    with self.subTest(manifest=manifest, kind=kind):
                        self.assertEqual({Path(row["path"]).name for row in data[kind]}, set(wanted))
