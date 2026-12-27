"""Run two offline scans of a known-positive checkout, keeping reports in scratch."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument("workspace", type=Path)
parser.add_argument("--changed", required=True)
parser.add_argument("--control", required=True, help="expected diagnostic code")
args = parser.parse_args()
work = Path(tempfile.mkdtemp(prefix="measure.", dir="scratch")).resolve()
print(work, flush=True)
env = dict(os.environ, WHIPPY_CACHE_DIR=str(work / "cache"), WHIPPY_TRACE="1",
           CARGO_NET_OFFLINE="true", RAYON_NUM_THREADS="4")
command = ["/usr/bin/time", "-l" if os.uname().sysname == "Darwin" else "-v",
           str(Path("target/release/whippy").resolve()), ".", "--changed", args.changed,
           "--message-format=json"]
reports = []
for label in ("cold", "warm"):
    run = subprocess.run(command, cwd=args.workspace, env=env, capture_output=True)
    (work / f"{label}.json").write_bytes(run.stdout)
    (work / f"{label}.time").write_bytes(run.stderr)
    report = json.loads(run.stdout)
    if run.returncode != 1 or args.control not in {d["code"] for d in report["diagnostics"]}:
        raise ValueError("missing positive control")
    reports.append(report)
    print(label, len(report["diagnostics"]), "findings", flush=True)
    for line in run.stderr.decode().splitlines():
        if any(term in line.lower() for term in ("semantic cache hit", "real ", "resident set",
                                                  "user time", "system time", "elapsed")):
            print(line)
if reports[0] != reports[1]:
    raise ValueError("reports differ")
if b"semantic cache hit" not in run.stderr:
    raise ValueError("no warm semantic reuse")
print(sum(path.stat().st_size for path in (work / "cache").iterdir()), "bytes cached")
