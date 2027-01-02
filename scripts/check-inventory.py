"""Compare opt-in native source inventory across fresh and served scans."""
import json
import os
from pathlib import Path
import runpy
import subprocess
from tempfile import TemporaryDirectory

from edit_observations import response
from rule_controls import BINARY, package

VISITORS = runpy.run_path(str(Path("scripts/check-native-syntax.py")))
ITEM = VISITORS["ITEM"]


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        src = root / "src"
        src.mkdir()
        nested = src / "nested"
        nested.mkdir()
        (root / "main.rs").write_text('#[path="src/active.rs"] mod active; fn main() {}')
        (src / "active.rs").write_text("pub fn active() {}")
        orphan = nested / "orphan.rs"
        orphan.write_text("fn orphan() {}")
        (nested / "exclude.rs").write_text("fn excluded() {}")
        (nested / "not-rust.txt").write_text("fn wrong() {}")
        outside = folder / "outside.rs"
        outside.write_text("fn escape() {}")
        (src / "escape.rs").symlink_to(outside)
        (src / "escape-dir").symlink_to(folder, target_is_directory=True)
        manifest = folder / "manifest.json"
        record = VISITORS["record"]()
        rule = record["rules"][0]
        record["rules"] = [rule]
        args = [BINARY, root, "--plugin-manifest", manifest, "--message-format=json"]
        env = dict(os.environ, WHIPPY_CACHE_DIR="")

        def install():
            manifest.write_text(json.dumps({"libraries": [record]}))

        def fresh():
            result = subprocess.run(args, env=env, capture_output=True, timeout=180)
            return json.loads(result.stdout)

        def paths(report):
            return [r["path"] for r in report["diagnostics"] if r["code"] == ITEM]

        install()
        assert sorted(paths(fresh())) == ["main.rs", "src/active.rs"]
        rule["inventory"] = {"roots": ["src/nested", "src"], "exclude": ["src/nested/exclude.rs"],
                             "edition": "2024"}
        install()
        active = "src/active.rs"
        original = [active, "src/nested/orphan.rs"]
        initial = fresh()
        assert paths(initial) == original, (paths(initial), initial["diagnostics"][:2])
        metrics = folder / "metrics"
        with subprocess.Popen([*args, "--serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              env=dict(env, WHIPPY_PLUGIN_METRICS=str(metrics))) as child:
            def scan(expected, counts=None):
                child.stdin.write(b"scan\n")
                child.stdin.flush()
                report = json.loads(response(child.stdout, 180))
                assert report == fresh()
                if expected is None:
                    assert report["outcome"] == "incomplete"
                    assert any(g["kind"] == "native_lint" for g in report["configuration_gaps"])
                    assert not paths(report)
                else:
                    assert paths(report) == expected, paths(report)
                    assert not any(g["kind"] == "native_lint" for g in report["configuration_gaps"])
                if counts:
                    latest = json.loads(metrics.read_text().splitlines()[-1])
                    assert latest == dict(zip(("syntax_parses", "callbacks"), counts)), latest

            try:
                scan(original, (3, 2))
                scan(original, (0, 0))
                extra = src / "other.rs"
                extra.write_text("fn other() {}")
                scan([*original, "src/other.rs"], (1, 1))
                renamed = extra.rename(src / "before.rs")
                scan([active, "src/before.rs", original[1]], (0, 1))
                renamed.unlink()
                scan(original)
                orphan.write_text("const EMPTY: () = ();")
                scan([active], (1, 1))
                orphan.chmod(0)
                try:
                    scan(None)
                finally:
                    orphan.chmod(0o600)
                orphan.write_text("fn orphan() {}")
                scan(original)
            finally:
                child.stdin.close()
                child.wait(timeout=180)
        for invalid in ("../", str(folder), "src/escape-dir"):
            rule["inventory"]["roots"] = [invalid]
            install()
            rejected = fresh()
            assert rejected["outcome"] in ("incomplete", "failed") and not paths(rejected)
        print("Verified inventory isolation, overlapping roots, edits, recovery and warm reuse")


if __name__ == "__main__":
    main()
