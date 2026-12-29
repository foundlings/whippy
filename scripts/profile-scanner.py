"""Sample the scanner on a locked workspace using macOS sample and time."""
import argparse
from hashlib import file_digest
import json
import os
from pathlib import Path
import signal
import subprocess
import time

from benchmark import cache_size, scan_record
from edit_observations import response, usage


def scanner_metrics(log):
    return [json.loads(line.removeprefix("whippy.scanner.v1 "))
            for line in log.splitlines() if line.startswith("whippy.scanner.v1 ")]


def launch(folder, name, workspace, binary, cache, serving=False):
    pid = folder / f"{name}.pid"
    command = [str(binary), str(workspace), "--compat=clippy", "--message-format=json"]
    if serving:
        command.append("--serve")
    env = dict(os.environ, WHIPPY_METRICS="1", CARGO_NET_OFFLINE="true",
               WHIPPY_CACHE_DIR=str(cache), CARGO_TARGET_DIR=str(folder / "cargo-target"),
               CARGO_BUILD_JOBS="2", WHIPPY_THREADS="2", RAYON_NUM_THREADS="2")
    with (folder / f"{name}.stderr").open("wb") as log:
        child = subprocess.Popen(
            ["/usr/bin/time", "-l", "/bin/sh", "-c",
             'printf "%s\\n" "$$" > "$1"; shift; exec "$@"', "profile", str(pid), *command],
            cwd=workspace, env=env, stdout=subprocess.PIPE, stderr=log,
            stdin=subprocess.PIPE if serving else subprocess.DEVNULL,
            start_new_session=True,
        )
    return child, pid


def start_sample(folder, phase, pid):
    wait_until = time.monotonic() + 1
    while time.monotonic() < wait_until:
        if pid.is_file() and (process := pid.read_text().strip()).isdigit():
            break
        time.sleep(0.005)
    else:
        return None
    with (folder / f"{phase}.sample.log").open("wb") as log:
        return subprocess.Popen(
            ["/usr/bin/sample", process, "1", "1", "-mayDie",
             "-file", str(folder / f"{phase}.stack.txt")], stdout=log, stderr=log)


def finish_sample(sampler):
    if sampler is not None:
        try:
            sampler.wait(timeout=10)
        except subprocess.TimeoutExpired:
            sampler.kill()
            sampler.wait()


def measure(folder, name, workspace, binary, cache, serving):
    child, pid = launch(folder, name, workspace, binary, cache, serving)
    if child.stdout is None:
        raise RuntimeError("missing scanner stdout")
    reports = []
    durations = []
    try:
        if serving:
            if child.stdin is None:
                raise RuntimeError("missing scanner stdin")
            for index in range(2):
                start = time.monotonic()
                child.stdin.write(b"scan\n")
                child.stdin.flush()
                sampler = start_sample(folder, f"{name}-{index + 1}", pid)
                try:
                    reports.append(response(child.stdout, 180))
                    durations.append(time.monotonic() - start)
                finally:
                    finish_sample(sampler)
            child.stdin.close()
            if child.wait(timeout=180) not in (0, 1, 3) or child.stdout.read():
                raise RuntimeError("unexpected served scanner exit")
        else:
            sampler = start_sample(folder, name, pid)
            try:
                raw, _ = child.communicate(timeout=180)
            finally:
                finish_sample(sampler)
            if child.returncode not in (0, 1, 3):
                raise RuntimeError(f"unexpected scanner exit {child.returncode}")
            reports.append(raw)
    finally:
        if child.poll() is None:
            os.killpg(child.pid, signal.SIGKILL)
            child.wait()
    for index, report in enumerate(reports, 1):
        (folder / f"{name}-{index}.json").write_bytes(report)
    log = (folder / f"{name}.stderr").read_text()
    data = ({"usage": usage(log), "seconds_with_sampling": durations} if serving else
            scan_record("syn", name, child.returncode, reports[0], log, cache_size(cache)))
    data["scanner_metrics"] = scanner_metrics(log)
    if len(data["scanner_metrics"]) != len(reports):
        raise RuntimeError("missing scanner metrics")
    return data, [json.loads(report) for report in reports]


def digest(path):
    with path.open("rb") as artifact:
        return file_digest(artifact, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("workspace", type=Path)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--samples", type=int, default=3)
    args = parser.parse_args()
    workspace, binary, output = (path.resolve() for path in
                                  (args.workspace, args.binary, args.output))
    if args.samples < 1:
        parser.error("--samples must be positive")
    worker = binary.with_name("whippy-worker")
    lock = workspace / "Cargo.lock"
    provenance = {
        "lock_sha256": digest(lock),
        "scanner_sha256": digest(binary),
        "worker_sha256": digest(worker),
    }
    output.mkdir(mode=0o700)
    (output / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    samples_reference = None
    for index in range(args.samples):
        folder = output / f"sample-{index + 1}"
        folder.mkdir()
        cold, initial = measure(folder, "cold", workspace, binary, folder / "batch-cache", False)
        warm, repeated = measure(folder, "warm", workspace, binary, folder / "batch-cache", False)
        served, served_reports = measure(folder, "served", workspace, binary,
                                         folder / "serve-cache", True)
        if samples_reference is None:
            samples_reference = initial[0]
        equivalent = all(samples_reference == report
                         for report in initial + repeated + served_reports)
        (folder / "metrics.json").write_text(json.dumps(
            dict(cold=cold, warm=warm, served=served, equal=equivalent), indent=2) + "\n")
        if not equivalent:
            raise RuntimeError("cold, warm or served reports differed within or between samples")
        if (digest(lock), digest(binary), digest(worker)) != (
                provenance["lock_sha256"], provenance["scanner_sha256"],
                provenance["worker_sha256"]):
            raise RuntimeError("the lockfile or analysis binaries changed mid-run")
        print(f"Completed sample {index + 1}/{args.samples}", flush=True)


if __name__ == "__main__":
    main()
