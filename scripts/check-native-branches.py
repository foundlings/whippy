"""Compare native finding reuse across two branch trees and plugin restarts."""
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
LIB = {"darwin": "lib{}.dylib", "linux": "lib{}.so", "win32": "{}.dll"}[sys.platform]
FIRST, SECOND = "demo::marker", "example::marker"


def record(name, code, level, options=""):
    path = TARGET / "debug" / LIB.format("whippy_fixture_" + name)
    return {"path": str(path), "sha256": sha256(path.read_bytes()).hexdigest(),
            "rules": [{"id": code, "level": level, "options": options}]}


def exercise(folder):
    root = package(folder)
    source = root / "main.rs"
    manifest = folder / "plugins.json"
    metrics = folder / "plugin.jsonl"
    env = dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true")
    args = [BINARY, root, "--message-format=json", "--plugin-manifest", manifest]

    def git(*command):
        subprocess.run(["git", "-c", "user.name=Control", "-c", "user.email=control@example.invalid",
                        "-c", "commit.gpgsign=false", "-c", "core.hooksPath=" + str(folder / "empty"),
                        *command], cwd=root, env=env, capture_output=True, check=True, timeout=30)

    def select(records):
        manifest.write_text(json.dumps({"libraries": records}))

    def clean():
        result = subprocess.run(args, capture_output=True, timeout=180, env=env)
        assert result.returncode in (1, 3), (result.returncode, result.stderr[:500])
        return json.loads(result.stdout)

    # Only the disposable fixture is a Git repository. The host stays alive.
    git("init", "-q", "-b", "first")
    source.write_text("mod a; fn main() { a::run(); }\n")
    (root / "a.rs").write_text("pub fn run() { /* TODO */ }\n")
    git("add", ".")
    git("commit", "-qm", "first")
    git("switch", "-qc", "second")
    source.write_text("mod b; fn main() { b::run(); }\n")
    (root / "a.rs").rename(root / "b.rs")
    git("add", ".")
    git("commit", "-qm", "second")
    git("switch", "-q", "first")
    first = record("good", FIRST, "warn")
    second = record("other", SECOND, "deny")
    select([first, second])
    with subprocess.Popen([*args, "--serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          env=dict(env, WHIPPY_PLUGIN_METRICS=str(metrics))) as child:
        def scan():
            child.stdin.write(b"scan\n")
            child.stdin.flush()
            return json.loads(response(child.stdout, 180))

        try:
            for branch, path, callbacks in [
                ("first", "a.rs", 4), ("first", "a.rs", 0),
                ("second", "b.rs", 4), ("second", "b.rs", 0), ("first", "a.rs", 0),
            ]:
                git("switch", "-q", branch)
                report = scan()
                reference = clean()
                assert report == reference, [k for k in report if report[k] != reference.get(k)]
                rows = [(d["code"], d["path"], d["severity"]) for d in report["diagnostics"]]
                assert sorted(rows) == [(FIRST, path, "warning"), (SECOND, path, "error")], rows
                actual = json.loads(metrics.read_text().splitlines()[-1])
                assert actual["callbacks"] == callbacks, (branch, actual)
            select([record("good", FIRST, "deny", "bad-span"), second])
            assert scan() == report
            assert clean()["outcome"] == "incomplete"
            select([second])
            assert scan() == report
            assert [d["code"] for d in clean()["diagnostics"]] == [SECOND]
        finally:
            child.stdin.close()
            child.wait(timeout=180)
    assert not (root / "target").exists()


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as directory:
        exercise(Path(directory).resolve())
