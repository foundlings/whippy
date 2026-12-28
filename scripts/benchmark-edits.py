"""Measure complete served reports on a generated graph with cache-free references."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import platform
import selectors
import signal
import subprocess
import tempfile
import time

from benchmark import cache_size
from edit_observations import batches, checked_report, distribution, same_report, usage
from edit_workspace import STATES, generate, positive


def environment(cache):
    env = dict(os.environ, WHIPPY_CACHE_DIR=str(cache), WHIPPY_METRICS="1",
               WHIPPY_THREADS="4", RAYON_NUM_THREADS="4", CARGO_NET_OFFLINE="true", LC_ALL="C")
    env.pop("WHIPPY_TRACE", None)
    return env


def timed(command):
    return ["/usr/bin/time", "-l" if platform.system() == "Darwin" else "-v", *command]


def run_reference(command, timeout):
    with subprocess.Popen(timed(command), stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          start_new_session=True, env=environment("")) as child:
        try:
            raw, log = child.communicate(timeout=timeout)
            return subprocess.CompletedProcess(command, child.returncode, raw, log)
        finally:
            if child.poll() is None:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait()


def response(pipe, timeout):
    deadline = time.monotonic() + timeout
    data = bytearray()
    with selectors.DefaultSelector() as selector:
        selector.register(pipe, selectors.EVENT_READ)
        while True:
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not selector.select(remaining):
                raise TimeoutError("served scan exceeded its reply deadline")
            chunk = os.read(pipe.fileno(), 65536)
            if not chunk:
                raise ValueError("worker exited before a complete report")
            data.extend(chunk)
            if b"\n" in chunk:
                if not data.endswith(b"\n") or data.count(b"\n") != 1:
                    raise ValueError("unexpected trailing response data")
                return data


def fresh_reports(args, command, provider, output):
    # Run references separately. Do not mix reference CPU and RSS into the serve session.
    clean, observations = {}, []
    for phase, source in STATES.items():
        if source in clean:
            continue
        provider.write_text(source)
        start = time.perf_counter_ns()
        result = run_reference(command, args.timeout)
        elapsed = (time.perf_counter_ns() - start) / 1e6
        (output / f"clean-{phase}.json").write_bytes(result.stdout)
        (output / f"clean-{phase}.stderr").write_bytes(result.stderr)
        clean[source] = checked_report(result.stdout, status=result.returncode,
                                       consumers=args.consumers, custom=phase == "public_signature")
        log = result.stderr.decode()
        modes = batches(log)
        if any(row["access"] != "disabled" for row in modes.values()):
            raise ValueError(("reference used cache", modes))
        observations.append(dict(phase=phase, milliseconds=elapsed, modes=modes, **usage(log)))
    return clean, observations


def sample(args, command, provider, output, clean):
    output.mkdir()
    cache = output / "cache"
    log = output / "session.stderr"
    provider.write_text(STATES["cold"])
    rows = []
    previous = 0
    with log.open("wb") as stderr:
        launched = time.perf_counter_ns()
        with subprocess.Popen(timed([*command, "--serve"]), stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, stderr=stderr, env=environment(cache),
                              start_new_session=True) as child:
            try:
                for phase, source in STATES.items():
                    if phase not in {"cold", "idle"}:
                        provider.write_text(source)
                    start = launched if phase == "cold" else time.perf_counter_ns()
                    child.stdin.write(b"scan\n")
                    child.stdin.flush()
                    raw = response(child.stdout, args.timeout)
                    elapsed = (time.perf_counter_ns() - start) / 1e6
                    (output / f"{phase}.json").write_bytes(raw)
                    with log.open("rb") as reader:
                        reader.seek(previous)
                        metrics = batches(reader.read().decode())
                        previous = reader.tell()
                    report = checked_report(raw, status=None, consumers=args.consumers,
                                            custom=phase == "public_signature")
                    same_report(clean[source], report, phase)
                    rows.append(dict(phase=phase, milliseconds=elapsed, modes=metrics,
                                     cache_bytes=cache_size(cache)))
                child.stdin.close()
                status = child.wait(timeout=args.timeout)
                if status != 1 or child.stdout.read():
                    raise ValueError(("unexpected final status or trailing output", status))
            finally:
                if child.poll() is None:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait()
    return {"requests": rows, "usage": usage(log.read_text())}


def summarize(sessions):
    result = {}
    for name in STATES:
        rows = [row for session in sessions for row in session["requests"] if row["phase"] == name]
        batches_seen = [batch for row in rows for batch in row["modes"].values()]
        total = sum(row["questions"] for row in batches_seen)
        reused = sum(row["reused"] for row in batches_seen)
        result[name] = {"milliseconds": distribution([row["milliseconds"] for row in rows]),
                        "cache_bytes": distribution([row["cache_bytes"] for row in rows]),
                        "questions": total, "reused": reused, "hit_rate": reused / total,
                        "batch_access": Counter(row["access"] for row in batches_seen),
                        "uncached_questions": total - reused}
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=Path("target/release/whippy"))
    parser.add_argument("--consumers", type=positive, default=2)
    parser.add_argument("--modules", type=int, default=0, help="extra files per dependent crate")
    parser.add_argument("--samples", type=positive, default=3)
    parser.add_argument("--timeout", type=positive, default=180, help="seconds per scan")
    args = parser.parse_args()
    if args.modules < 0:
        parser.error("expected nonnegative --modules")
    Path("scratch").mkdir(exist_ok=True)
    output = Path(tempfile.mkdtemp(dir="scratch", prefix="edits.")).resolve()
    print(output, flush=True)
    root = output / "workspace"
    provider = generate(root, args.consumers, args.modules)
    command = [args.binary.resolve(), root, "--message-format=json", "--evidence"]
    clean, references = fresh_reports(args, command, provider, output)
    sessions = []
    for index in range(args.samples):
        sessions.append(sample(args, command, provider, output / f"sample-{index}", clean))
        print(f"verified {index + 1}/{args.samples} sessions", flush=True)
    if (root / "target").exists():
        raise ValueError("unexpected build artifacts")
    resources = {name: distribution([session["usage"][name] for session in sessions])
                 for name in ("cpu_user_seconds", "cpu_system_seconds", "max_rss_bytes")}
    result = {"consumers": args.consumers, "modules": args.modules, "sessions": sessions,
              "fresh": references, "summary": summarize(sessions), "session_resources": resources}
    (output / "results.json").write_text(json.dumps(result, sort_keys=True, indent=2) + "\n")
    for phase, row in result["summary"].items():
        print(phase, row["milliseconds"], "reused", row["reused"], "of", row["questions"])


if __name__ == "__main__":
    main()
