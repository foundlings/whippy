"""Compare served and clean native verdicts as declared inputs change."""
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
LIB = TARGET / "debug" / ("libwhippy_fixture_auxiliary." + ("dylib" if sys.platform == "darwin" else "so"))
PREFIX = "fixture_aux::"


def exercise(folder, root, declaration, *, shared=False, options=""):
    manifest = folder / "plugins.json"
    metrics = folder / "metrics.jsonl"
    rules = [{"id": PREFIX + "plain", "level": "warn"}]
    for name in (["policy", "shared"] if shared else ["policy"]):
        rules.append({"id": PREFIX + name, "level": "warn", "options": options,
                      "auxiliary": declaration})
    manifest.write_text(json.dumps({"libraries": [{
        "path": str(LIB), "sha256": sha256(LIB.read_bytes()).hexdigest(), "rules": rules}]}))
    args = [BINARY, root, "--message-format=json", "--plugin-manifest", manifest]
    env = dict(os.environ, WHIPPY_CACHE_DIR="")
    policy = root / "policy.txt"
    directory = root / "rules"
    with subprocess.Popen([*args, "--serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          env=dict(env, WHIPPY_PLUGIN_METRICS=str(metrics))) as child:
        def scan(expected, callbacks, tables):
            child.stdin.write(b"scan\n")
            child.stdin.flush()
            report = json.loads(response(child.stdout, 180))
            fresh = subprocess.run(args, capture_output=True, timeout=180, env=env)
            assert report == json.loads(fresh.stdout), report
            counts = json.loads(metrics.read_text().splitlines()[-1])
            assert (counts["callbacks"], counts["auxiliary_tables"]) == (callbacks, tables), counts
            rows = sorted((row["code"], row["message"]) for row in report["diagnostics"]
                          if row["code"].startswith(PREFIX))
            wanted = [(PREFIX + "plain", "plain")]
            if expected is None:
                assert report["outcome"] == "incomplete", report
                assert any(g["kind"] == "native_lint" for g in report["configuration_gaps"])
            else:
                assert report["outcome"] == "findings", report
                wanted += [(rule["id"], expected) for rule in rules[1:]]
            assert rows == wanted, (rows, wanted)
        try:
            if options:
                scan(None, 2, 1)
                scan(None, 1, 0)
                return
            if declaration["files"] != ["policy.txt"]:
                scan(None, 1, 0)
                return
            scan("one|a,b", len(rules), 1)
            scan("one|a,b", 0, 0)
            policy.write_text("two")
            scan("two|a,b", len(rules) - 1, 1)
            (directory / "c").write_text("ignored")
            scan("two|a,b,c", len(rules) - 1, 1)
            (directory / "c").rename(directory / "aa")
            scan("two|a,aa,b", len(rules) - 1, 1)
            (directory / "aa").unlink()
            scan("two|a,b", 0, 0)
            policy.unlink()
            scan(None, 0, 0)
            scan(None, 0, 0)
            policy.symlink_to(folder / "secret")
            scan(None, 0, 0)
            policy.unlink()
            policy.write_text("one")
            scan("one|a,b", 0, 0)
            directory.chmod(0)
            try:
                scan(None, 0, 0)
            finally:
                directory.chmod(0o700)
            scan("one|a,b", 0, 0)
        finally:
            child.stdin.close()
            child.wait(timeout=180)


if __name__ == "__main__" and os.name == "posix":
    with TemporaryDirectory(dir="scratch") as tmp:
        folder = Path(tmp).resolve()
        root = package(folder)
        (root / "main.rs").write_text("fn main() {}\n")
        (folder / "secret").write_text("secret")
        (root / "hidden.txt").write_text("secret")
        (root / "policy.txt").write_text("one")
        (root / "rules").mkdir()
        for entry in ("b", "a"):
            (root / "rules" / entry).touch()
        inputs = {"files": ["policy.txt"], "directories": ["rules"]}
        exercise(folder, root, inputs)
        exercise(folder, root, inputs, shared=True)
        exercise(folder, root, inputs, options="hidden.txt")
        exercise(folder, root, dict(inputs, files=["../secret"]))
        assert not (root / "target").exists()
        print("Declared file and membership changes, sharing, refusal and recovery verified")
