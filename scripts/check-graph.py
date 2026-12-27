"""Trace Cargo resolutions and force source and dependency edits in one session."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

folder = Path(tempfile.mkdtemp(prefix="graph.", dir="scratch")).resolve()
print(folder, flush=True)
root = folder / "workspace"
src = root / "src"
src.mkdir(parents=True)
manifest = root / "Cargo.toml"
manifest.write_text("[workspace]\n[package]\nname='app'\nversion='0.1.0'\nedition='2024'\n")
file = src / "lib.rs"
file.write_text("")
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)
subprocess.run(["git", "init", "-q"], cwd=root, check=True)


def baseline():
    subprocess.run(["git", "add", "Cargo.toml", "Cargo.lock"], cwd=root, check=True)
    subprocess.run(["git", "-c", "user.name=Control", "-c", "user.email=control@example.invalid",
                    "commit", "-qm", "Record fixture inputs\n\nCo-Authored-By: GPT-6 <noreply@openai.com>"],
                   cwd=root, check=True)


subprocess.run(["git", "add", "src/lib.rs"], cwd=root, check=True)
baseline()

trace = folder / "trace"
proxy = folder / "cargo"
proxy.write_text("""#!/bin/sh
printf '%s\\n' "$*" >> "$TRACE"
exec "$REAL_CARGO" "$@"
""")
proxy.chmod(0o700)
env = dict(os.environ, CARGO=str(proxy), REAL_CARGO=shutil.which("cargo"),
           TRACE=str(trace), CARGO_NET_OFFLINE="true")
with subprocess.Popen(["target/release/whippy", root, "--serve", "--evidence", "--base", "HEAD"],
                      env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as process:
    counts = []
    for value in ["unwrap", "is_some", "is_none"]:
        if value == "is_none":
            with manifest.open("a") as out:
                out.write("[features]\ncontrol=[]\n")
            baseline()
        file.write_text(f"pub fn f(x: Option<u8>) {{ x.{value}(); }}")
        process.stdin.write(b"scan\n")
        process.stdin.flush()
        report = json.loads(process.stdout.readline())
        if report["outcome"] != "incomplete" or report["comparison"]["strategy"] != "local":
            raise ValueError(report)
        calls = [fact["answer"].get("definition", {}).get("method", {})
                 for fact in report["evidence"]["src/lib.rs"] if fact["ask"]["want"] == "definition"]
        if [c.get("name") for c in calls] != [value] or calls[0]["owner"].get("path") != "option::Option":
            raise ValueError(calls)
        counts.append(sum("metadata" in line and "--locked" in line and "--filter-platform" in line
                          for line in trace.read_text().splitlines()))
    process.stdin.close()
    if process.stdout.read() or process.wait() != 3:
        raise ValueError("unexpected session exit")
if counts != [1, 1, 2]:
    raise ValueError(f"expected one reuse then invalidation, saw {counts}")
print("Resolved Cargo graph calls", counts)
