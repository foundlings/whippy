"""Measure cold, warm and edited full scans without building inspected packages."""
import argparse
import json
import os
from pathlib import Path
import platform
import re
import subprocess
from tempfile import mkdtemp
import time

OPTION_PROVIDER = "pub fn get() -> Option<u8> { Some(1) }\n"
CUSTOM_PROVIDER = "pub struct Custom;\nimpl Custom { pub fn unwrap(self) -> u8 { 2 } }\npub fn get() -> Custom { Custom }\n"
SELF_SOURCE = "pub fn positive_control() { let _ = Some(1u8).unwrap(); }\n"


def canonical_json(raw):
    value = json.loads(raw)
    return json.dumps(value, sort_keys=True, separators=(",", ":"))


def rule_counts(raw):
    report = json.loads(raw)
    counts = {}
    for diagnostic in report.get("diagnostics", []):
        code = diagnostic.get("code") or "uncoded"
        counts[code] = counts.get(code, 0) + 1
    return dict(sorted(counts.items()))


def parse_time_output(output):
    parsed = {}
    for key, pattern in (("cpu_user_seconds", r"([0-9.]+)\s*user"),
                         ("cpu_system_seconds", r"([0-9.]+)\s*(?:system|sys)"),
                         ("wall_seconds", r"([0-9:]+(?:\.[0-9]+)?)elapsed")):
        match = re.search(pattern, output)
        if match:
            value = match.group(1)
            if key == "wall_seconds" and ":" in value:
                minutes, seconds = value.split(":", 1)
                parsed[key] = float(minutes) * 60 + float(seconds)
            else:
                parsed[key] = float(value)
    for label, key in (("User", "cpu_user_seconds"), ("System", "cpu_system_seconds")):
        match = re.search(rf"{label} time \(seconds\):\s*([0-9.]+)", output)
        if match:
            parsed[key] = float(match.group(1))
    if "wall_seconds" not in parsed:
        match = re.search(r"Elapsed \(wall clock\) time .*?: ([0-9:]+(?:\.[0-9]+)?)", output)
        if match:
            value = match.group(1)
            parts = [float(part) for part in value.split(":")]
            parsed["wall_seconds"] = sum(part * 60 ** (len(parts) - index - 1)
                                          for index, part in enumerate(parts))
    if "wall_seconds" not in parsed:
        match = re.search(r"([0-9.]+) real", output)
        if match:
            parsed["wall_seconds"] = float(match.group(1))
    rss = re.search(r"([0-9]+)\s*maximum resident set size", output)
    if rss:
        parsed["max_rss_bytes"] = int(rss.group(1))
    else:
        rss = re.search(r"Maximum resident set size \(kbytes\): ([0-9]+)", output)
        if rss:
            parsed["max_rss_bytes"] = int(rss.group(1)) * 1024
    return parsed


def scan_record(project, phase, return_code, stdout, stderr, cache_bytes):
    if return_code not in (0, 1, 3):
        raise RuntimeError(f"{project} {phase} scan exited with {return_code}")
    report = json.loads(stdout)
    metrics = parse_time_output(stderr)
    expected = {"wall_seconds", "cpu_user_seconds", "cpu_system_seconds", "max_rss_bytes"}
    missing = expected.difference(metrics)
    if missing:
        raise ValueError(f"time output missing metrics: {sorted(missing)}")
    return {"project": project, "phase": phase, "return_code": return_code,
            "wall_seconds": metrics["wall_seconds"],
            "cpu_user_seconds": metrics["cpu_user_seconds"],
            "cpu_system_seconds": metrics["cpu_system_seconds"],
            "max_rss_bytes": metrics["max_rss_bytes"],
            "cache_bytes": cache_bytes, "diagnostic_counts": rule_counts(stdout),
            "gaps": report.get("configuration_gaps", [])}


def cache_size(directory):
    return sum(path.stat().st_size for path in directory.rglob("*") if path.is_file())


def timed_command(command, cwd, env):
    timer = ["/usr/bin/time", "-l"] if platform.system() == "Darwin" else ["/usr/bin/time", "-v"]
    start = time.monotonic()
    process = subprocess.run(timer + command, cwd=cwd, env=dict(env, LC_ALL="C"),
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
    elapsed = time.monotonic() - start
    return process, elapsed


def run_scan(binary, workspace, cache, artifacts, project, phase, enabled=True):
    env = dict(os.environ, WHIPPY_CACHE_DIR=str(cache) if enabled else "",
               WHIPPY_TRACE="1", CARGO_NET_OFFLINE="true", RAYON_NUM_THREADS="4")
    process, observed = timed_command([str(binary), str(workspace), "--message-format=json"],
                                      workspace, env)
    (artifacts / f"{project}-{phase}.json").write_bytes(process.stdout)
    (artifacts / f"{project}-{phase}.stderr").write_bytes(process.stderr)
    record = scan_record(project, phase, process.returncode, process.stdout,
                         process.stderr.decode(errors="replace"), cache_size(cache))
    record["observed_wall_seconds"] = observed
    return record, canonical_json(process.stdout)


def write_synthetic(root):
    (root / "src").mkdir(parents=True)
    (root / "Cargo.toml").write_text('[workspace]\n[package]\nname="benchmark-control"\nversion="0.1.0"\nedition="2024"\n')
    (root / "Cargo.lock").write_text('version = 4\n\n[[package]]\nname = "benchmark-control"\nversion = "0.1.0"\n')
    (root / "src/lib.rs").write_text('#![deny(clippy::unwrap_used)]\nmod provider;\npub fn read() -> u8 { provider::get().unwrap() }\n')
    provider = root / "src/provider.rs"
    provider.write_text(OPTION_PROVIDER)
    return provider


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workspace", type=Path, default=Path.cwd(), help="Whippy checkout to scan")
    parser.add_argument("--binary", type=Path, default=Path("target/release/whippy"))
    parser.add_argument("--scratch", type=Path, default=Path("scratch"))
    args = parser.parse_args()
    workspace = args.workspace.resolve()
    binary = args.binary.resolve()
    if not binary.is_file():
        parser.error(f"scanner binary does not exist: {binary}; build Whippy before running the harness")
    args.scratch.mkdir(parents=True, exist_ok=True)
    artifacts = Path(mkdtemp(prefix="benchmark.", dir=args.scratch)).resolve()
    records = []
    own_cache = artifacts / "cache-self"
    own_cache.mkdir()
    for phase in ("cold", "warm"):
        record, report = run_scan(binary, workspace, own_cache, artifacts, "whippy", phase)
        records.append(record)
        if phase == "cold":
            self_report = report
        elif report != self_report:
            raise ValueError("Whippy cold and warm full JSON reports differ")

    synthetic = artifacts / "synthetic"
    provider = write_synthetic(synthetic)
    synthetic_cache = artifacts / "cache-synthetic"
    synthetic_cache.mkdir()
    for phase in ("cold", "warm"):
        record, report = run_scan(binary, synthetic, synthetic_cache, artifacts, "synthetic", phase)
        records.append(record)
        if phase == "cold":
            positive_report = report
            if record["diagnostic_counts"] != {"clippy::unwrap_used": 1} or record["return_code"] != 1:
                raise ValueError("synthetic Option provider did not trigger the unwrap positive control")
        elif report != positive_report:
            raise ValueError("synthetic cold and warm full JSON reports differ")

    provider.write_text(CUSTOM_PROVIDER)
    edited, edited_report = run_scan(binary, synthetic, synthetic_cache, artifacts,
                                     "synthetic", "edited")
    records.append(edited)
    disabled_cache = artifacts / "cache-disabled"
    disabled_cache.mkdir()
    disabled, disabled_report = run_scan(binary, synthetic, disabled_cache, artifacts,
                                         "synthetic", "edited-cache-disabled", enabled=False)
    records.append(disabled)
    if edited_report != disabled_report:
        raise ValueError("edited cached and cache-disabled full JSON reports differ")
    if "clippy::unwrap_used" in edited["diagnostic_counts"]:
        raise ValueError("custom provider same-name method should quiet the unwrap control")
    summary = {"command": "python3 scripts/benchmark.py", "binary": str(binary),
               "workspace": str(workspace), "artifacts": str(artifacts),
               "units": {"wall_seconds": "seconds", "cpu_user_seconds": "seconds",
                         "cpu_system_seconds": "seconds", "max_rss_bytes": "bytes",
                         "cache_bytes": "bytes"}, "runs": records}
    (artifacts / "summary.json").write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n")
    print(json.dumps(summary, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
