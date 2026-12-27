"""Check the release CLI against an independent workspace inventory on macOS."""
import argparse
import json
import os
import subprocess
import tempfile
from time import perf_counter
from collections import Counter
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("--session", action="store_true")
parser.add_argument("--control-only", action="store_true")
args = parser.parse_args()

os.environ["RAYON_NUM_THREADS"] = "4"
os.environ["CARGO_NET_OFFLINE"] = "true"
binary = Path("target/release/whippy")
folder = Path(tempfile.mkdtemp(prefix="scan.", dir="scratch"))
print(folder, flush=True)


def single(root, name):
    log = folder / (name + ".json")
    timing = folder / (name + ".time")
    with log.open("wb") as out, timing.open("wb") as err:
        run = subprocess.run(["/usr/bin/time", "-l", binary, root, "--message-format=json"],
                             stdout=out, stderr=err)
    print(timing.read_text(), flush=True)
    report = json.loads(log.read_text())
    if run.returncode != {"findings": 1, "incomplete": 3, "clean": 0}.get(report["outcome"]):
        raise ValueError(f"scan failed, inspect {log}")
    print(report["scope"], Counter(d["code"] for d in report["diagnostics"]), flush=True)
    return report


def session(root, name):
    timing = folder / (name + ".time")
    with timing.open("wb") as err, subprocess.Popen(
        ["/usr/bin/time", "-l", binary, root, "--serve"],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err,
    ) as worker:
        def request(label):
            start = perf_counter()
            worker.stdin.write(b"scan\n")
            worker.stdin.flush()
            raw = worker.stdout.readline()
            elapsed = perf_counter() - start
            log = folder / f"{name}-{label}.json"
            log.write_bytes(raw)
            report = json.loads(raw)
            print(name, label, f"{elapsed:.3f}s", report.get("scope"),
                  Counter(d["code"] for d in report["diagnostics"]), flush=True)
            if report["outcome"] == "failed":
                raise ValueError(f"setup failed, inspect {log}")
            return report

        first = request("cold")
        last = request("warm")
        if first != last:
            raise ValueError("unchanged scan drift")
        if root == control:
            (control / "src/broken.rs").write_text("pub fn repaired(){}")
            (control / "src/absent.rs").write_text("")
            (control / "clippy.toml").write_text("disallowed-names=['fixture']")
            last = request("edited")
            if last["diagnostics"] or not any(
                gap.get("option") == "disallowed-names"
                for gap in last["configuration_gaps"]
            ):
                raise ValueError("stale graph, source or configuration")
        worker.stdin.close()
        if worker.stdout.read():
            raise ValueError("unexpected response after EOF")
        if worker.wait() != {"findings": 1, "incomplete": 3, "clean": 0}[last["outcome"]]:
            raise ValueError("exit status mismatch")
    print(timing.read_text(), flush=True)
    return first


scan = session if args.session else single
control = folder / "control"
(control / "src").mkdir(parents=True)
(control / "Cargo.toml").write_text(
    "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'\n")
(control / "src/lib.rs").write_text("mod broken; #[cfg(test)] mod absent;")
(control / "src/broken.rs").write_text("fn broken( {")
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=control, check=True)
sample = scan(control, "positive")
if sample["scope"] != {"members": 1, "units": 2, "parsed_visits": 2} or not {
    ("parse", "normal"), ("inspect", "test")
} <= {(d["code"], d["mode"]) for d in sample["diagnostics"]}:
    raise ValueError("failed positive control")
if args.control_only:
    raise SystemExit(0)
members = json.loads(Path("scratch/meta.json").read_text())["workspace_members"]
full = scan("scratch/full", "full")
if not members or full["scope"]["members"] != len(members):
    raise ValueError("workspace population differs from cargo metadata")
