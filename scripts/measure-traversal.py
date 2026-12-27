"""Measure discovery and shared syntax extraction without policy evaluation or worker IO."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
from time import perf_counter

parser = argparse.ArgumentParser()
parser.add_argument("--control-only", action="store_true")
parser.add_argument("--root", type=Path, default=Path("scratch/full"))
parser.add_argument("--base")
args = parser.parse_args()
folder = Path(tempfile.mkdtemp(prefix="traversal.", dir="scratch"))
print(folder, flush=True)
env = dict(os.environ, CARGO_NET_OFFLINE="true")
env.pop("RAYON_NUM_THREADS", None)


def measure(root, label, base=None):
    command = ["/usr/bin/time", "-l", "target/release/whippy", root,
               "--traversal-only", "--serve"]
    if base:
        command.extend(["--base", base])
    timing = folder / f"{label}.time"
    with timing.open("wb") as err, subprocess.Popen(
        command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err, env=env,
    ) as process:
        reports = []
        for state in ("cold", "warm"):
            start = perf_counter()
            process.stdin.write(b"scan\n")
            process.stdin.flush()
            line = process.stdout.readline()
            elapsed = perf_counter() - start
            (folder / f"{label}-{state}.json").write_bytes(line)
            report = json.loads(line)
            print(label, state, f"{elapsed:.3f}s", report.get("scope"), report.get("traversal"),
                  report.get("comparison"), flush=True)
            if report["outcome"] != "incomplete" or report["diagnostics"]:
                raise ValueError(report["diagnostics"][:2])
            if {"kind": "traversal_only"} not in report["configuration_gaps"]:
                raise ValueError("timing run missing explicit coverage gap")
            reports.append(report)
        process.stdin.close()
        if process.stdout.read() or process.wait() != 3:
            raise ValueError("incorrect traversal termination")
    first, second = reports
    if base and first["comparison"] != second["comparison"]:
        raise ValueError("changed selection")
    if (not base and first["scope"] != second["scope"]) or second["traversal"]["parses"]:
        raise ValueError("unstable traversal or missed reuse")
    print(timing.read_text(), flush=True)
    return first


control = folder / "control"
src = control / "src"
src.mkdir(parents=True)
(control / "Cargo.toml").write_text(
    "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'\n"
    "[features]\ndefault=['on']\non=[]\n")
(src / "lib.rs").write_text('mod a; #[cfg(feature="on")] mod b; #[path="a.rs"] mod alias;')
for name in ("a", "b"):
    (src / f"{name}.rs").write_text("compile_error!(\"never build\");")
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=control, check=True)
sample = measure(control, "control")
if sample["scope"]["parsed_visits"] != 8 or sample["traversal"] != {
        "distinct_files": 3, "syntax_keys": 2, "parses": 2}:
    raise ValueError("failed parse control")
if not args.control_only:
    full = measure(args.root, "snapshot", args.base)
    if args.base:
        if not full["comparison"]["changed_paths"] or not full["comparison"]["selected_units"]:
            raise ValueError("empty base comparison")
    elif full["scope"]["members"] != len(json.loads(Path("scratch/host.json").read_bytes())["workspace_members"]):
        raise ValueError("member inventory mismatch")
