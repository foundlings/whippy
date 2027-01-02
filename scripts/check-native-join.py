"""Compare a full workspace callback with two independent versioned joins."""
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
NAMES = ("full", "incremental", "second")
PREFIX = "fixture_join::"


def exercise(folder, root, options="", *, incomplete=False):
    manifest = folder / "plugins.json"
    metrics = folder / "metrics.jsonl"
    rules = [{"id": PREFIX + name, "level": "warn", "options": options if name != "full" else "",
              "inventory": {"roots": ["src"], "edition": "2024"}}
             for name in NAMES]
    manifest.write_text(json.dumps({"libraries": [{
        "path": str(LIB), "sha256": sha256(LIB.read_bytes()).hexdigest(), "rules": rules}]}))
    args = [BINARY, root, "--message-format=json", "--plugin-manifest", manifest]
    env = dict(os.environ, WHIPPY_CACHE_DIR="")
    a, b, z, added, renamed = (root / "src" / (name + ".rs") for name in "abzcr")
    a.write_text("// use x\n")
    b.write_text("// def y\n")
    z.write_text("// use y\n")
    with subprocess.Popen([*args, "--serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          env=dict(env, WHIPPY_PLUGIN_METRICS=str(metrics))) as child:
        def scan(expected, calls=None, entries=None):
            child.stdin.write(b"scan\n")
            child.stdin.flush()
            report = json.loads(response(child.stdout, 180))
            fresh = subprocess.run(args, capture_output=True, timeout=180, env=env)
            assert report == json.loads(fresh.stdout), report["diagnostics"]
            assert not (root / "target").exists()
            outcome = "incomplete" if incomplete or not expected else "findings"
            assert report["outcome"] == outcome, (options, report["outcome"], report["configuration_gaps"])
            assert [g["kind"] for g in report["configuration_gaps"] if g["kind"] != "native_lint"] == ["declared_features"]
            gaps = [g for g in report["configuration_gaps"] if g["kind"] == "native_lint"]
            assert len(gaps) == (2 if incomplete else 0), gaps
            for name in NAMES:
                rows = [row for row in report["diagnostics"] if row["code"] == PREFIX + name]
                actual = [(r["path"], r["message"], r["line"], r["column"],
                           r["primary_spans"][0]["end_column"], r["severity"]) for r in rows]
                wanted = [] if incomplete and name != "full" else [
                    (f"src/{file}.rs", "missing " + symbol, 1, 1, 3, "warning") for file, symbol in expected]
                assert actual == wanted, (options, name, actual, wanted)
            counts = json.loads(metrics.read_text().splitlines()[-1])
            if calls is not None:
                assert counts["callbacks"] == calls, counts
                assert counts["fact_entries"] == entries, counts
            print(options or "success", counts, flush=True)
        try:
            if options:
                counts = {"missing": (5, 0), "version": (5, 0), "decline": (11, 6),
                          "cancel": (7, 4), "no_fallback": (11, 6), "invalid": (9, 6)}
                scan([("a", "x")], *counts[options])
                return
            scan([("a", "x")], 9, 6)
            scan([("a", "x")], 0, 6)
            added.write_text("// def x\n")
            scan([], 5, 8)
            b.write_text("// def k\n")
            scan([("z", "y")], 5, 10)
            added.unlink()
            scan([("a", "x"), ("z", "y")], 3, 10)
            a.rename(renamed)
            scan([("r", "x"), ("z", "y")], 5, 12)
            renamed.rename(a)
            b.write_text("// def y\n")
            scan([("a", "x")], 0, 12)
        finally:
            child.stdin.close()
            child.wait(timeout=30)


with TemporaryDirectory(dir="scratch") as temporary:
    folder = Path(temporary).resolve()
    root = package(folder)
    (root / "main.rs").write_text("fn main() {}\n")
    (root / "src").mkdir()
    exercise(folder, root)
    for failure in ("missing", "version", "decline"):
        exercise(folder, root, failure)
    for failure in ("cancel", "no_fallback", "invalid"):
        exercise(folder, root, failure, incomplete=True)
