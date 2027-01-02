"""Compare checked target batches through the CLI and daemon."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from edit_observations import response
from rule_controls import BINARY, package

TARGET = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
LIB = TARGET / "debug" / ("libwhippy_fixture_join." + ("dylib" if sys.platform == "darwin" else "so"))


def exercise(folder, root, failure):
    manifest = folder / "plugins.json"
    rules = [{"id": "fixture_join::" + name, "level": "warn", "options": failure if name == "targets" else "",
              "inventory": {"roots": ["src"], "edition": "2024"}} for name in ("targets", "full")]
    manifest.write_text(json.dumps({"libraries": [{
        "path": str(LIB), "sha256": sha256(LIB.read_bytes()).hexdigest(), "rules": rules}]}))
    args = [BINARY, root, "--message-format=json", "--plugin-manifest", manifest]
    env = dict(os.environ, WHIPPY_CACHE_DIR="")
    metrics = folder / "metrics.jsonl"
    with subprocess.Popen([*args, "--serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=dict(env, WHIPPY_PLUGIN_METRICS=str(metrics))) as child:
        try:
            for text, calls in zip(("é", "é", "e", "é"), (2, 1, 2, 1) if failure else (2, 0, 2, 0)):
                (root / "src/b.rs").write_text(f"// {text}\n")
                fresh = subprocess.run(args, capture_output=True, timeout=120, env=env)
                assert fresh.stdout, fresh.stderr
                child.stdin.write(b"scan\n")
                child.stdin.flush()
                report = json.loads(response(child.stdout, 120))
                assert report == json.loads(fresh.stdout), report
                assert not (root / "target").exists()
                counts = json.loads(metrics.read_text().splitlines()[-1])
                assert counts["callbacks"] == calls, (failure, text, counts)
                diagnostics = report["diagnostics"]
                assert [r["message"] for r in diagnostics if r["code"] == "fixture_join::full"] == ["missing x"], diagnostics
                rows = [r for r in diagnostics if r["code"] == "fixture_join::targets"]
                gaps = [g for g in report["configuration_gaps"] if g["kind"] == "native_lint"]
                assert len(gaps) == int(bool(failure) and text == "é"), report
                assert report["outcome"] == ("incomplete" if gaps else "findings"), report["outcome"]
                if failure or text == "e":
                    assert not rows, rows
                    continue
                assert len(rows) == 4 and all(r["severity"] == "warning" and r["message"] == "marker" for r in rows)
                sites = [(r["location_kind"], r.get("path"), r.get("column")) for r in rows]
                assert sites == [("whole", "src/a.rs", None), ("span", "src/b.rs", 1),
                                 ("span", "src/b.rs", 4), ("virtual", None, None)], sites
                edit = rows[2]["suggestions"][0]
                assert edit["applicability"] == "MachineApplicable"
                assert edit["edits"][0]["replacement"] == "e"
                assert rows[2]["primary_spans"][0]["end_column"] == 5
                related, = rows[2]["related_spans"]
                assert (related["path"], related["column"], related["end_column"]) == ("src/a.rs", 1, 3)
        finally:
            child.stdin.close()
            child.wait(timeout=30)


with TemporaryDirectory(dir="scratch") as temporary:
    folder = Path(temporary).resolve()
    root = package(folder)
    (root / "main.rs").write_text("fn main() {}\n")
    (root / "src").mkdir()
    (root / "src/a.rs").write_text("// use x\n")
    for mode in ("", "unknown", "stale", "split", "conflict"):
        exercise(folder, root, mode)
