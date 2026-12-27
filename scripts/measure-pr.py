"""Time release scans against the disposable base created by prepare-pr.py."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile
from time import perf_counter

parser = argparse.ArgumentParser()
parser.add_argument("--root", type=Path, required=True)
parser.add_argument("--base", required=True)
parser.add_argument("--observe", action="store_true")
args = parser.parse_args()
folder = Path(tempfile.mkdtemp(prefix="prscan.", dir="scratch"))
print(folder, flush=True)
env = dict(os.environ, CARGO_NET_OFFLINE="true")
env.pop("RAYON_NUM_THREADS", None)
changed = subprocess.check_output(["git", "-C", args.root, "diff", "--name-only",
                                   args.base, "--"], text=True).splitlines()
if not 5 <= len(changed) <= 60 or not all(name.endswith(".rs") for name in changed):
    raise ValueError(changed)
command = ["/usr/bin/time", "-l", "target/release/whippy", args.root, "--base",
           args.base, "--serve"]
if args.observe:
    command.append("--evidence")
timing = folder / "session.time"
with timing.open("wb") as err, subprocess.Popen(
    command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err, env=env,
) as process:
    previous = None
    for label in ("cold", "warm"):
        start = perf_counter()
        process.stdin.write(b"scan\n")
        process.stdin.flush()
        line = process.stdout.readline()
        elapsed = perf_counter() - start
        (folder / f"{label}.json").write_bytes(line)
        report = json.loads(line)
        if report["outcome"] not in {"findings", "incomplete", "clean"}:
            raise ValueError(report["diagnostics"][:3])
        scope = report["comparison"]
        if (scope["changed_paths"] != len(changed) or scope["strategy"] != "local"
                or not 0 < scope["selected_units"] < report["scope"]["units"]):
            raise ValueError(scope)
        if {"kind": "worker_missing"} in report["configuration_gaps"]:
            raise ValueError("semantic worker missing")
        if args.observe:
            counts = Counter(fact["answer"]["definition"]["method"]["owner"]["kind"]
                             for facts in report["evidence"].values() for fact in facts
                             if "method" in fact["answer"].get("definition", {}))
            if not counts["inherent"]:
                raise ValueError("no method positive control")
            print("evidence files", len(report["evidence"]), counts, flush=True)
        current = [report[key] for key in ("outcome", "comparison", "diagnostics", "configuration_gaps")]
        if previous is not None and previous != current:
            raise ValueError("unstable verdicts")
        previous = current
        print(label, f"{elapsed:.3f}s", scope, report["scope"],
              Counter(d["code"] for d in report["diagnostics"]), flush=True)
    process.stdin.close()
    if process.stdout.read() or process.wait() != {"findings": 1, "incomplete": 3, "clean": 0}[report["outcome"]]:
        raise ValueError("unexpected termination")
print(timing.read_text(), flush=True)
