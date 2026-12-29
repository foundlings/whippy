"""Check opt-in scanner counters against complete ordinary and served reports."""
import argparse
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from benchmark import timed_command
from edit_observations import response, usage
from rule_controls import BINARY, package

PREFIX = b"whippy.scanner.v1 "
COUNT_FIELDS = ("source_visits", "reads", "parse_attempts", "fact_extractions", "cache_hits")
TIME_FIELDS = ("traversal_ns", "read_hash_ns", "parse_ns", "fact_extraction_ns")
BASELINE = "pub fn value() -> u32 { 1 }\n"
EDITED = "pub fn value() -> u32 { 2 }\n"
MALFORMED = "pub fn value( -> u32 { 2 }\n"


def counters(stderr, expected, workspace):
    rows = [line for line in stderr.splitlines() if line.startswith(PREFIX)]
    if len(rows) != len(expected):
        raise ValueError(("scanner metrics record count", len(expected), len(rows)))
    for line, counts in zip(rows, expected):
        if os.fsencode(workspace) in line:
            raise ValueError("scanner metrics contain a workspace path")
        row = json.loads(line.removeprefix(PREFIX))
        actual = tuple(row[field] for field in COUNT_FIELDS)
        if actual != counts:
            raise ValueError(("scanner counts", counts, actual))
        if any(type(row[field]) is not int or row[field] < 0 for field in TIME_FIELDS):
            raise ValueError("invalid scanner durations")
        if row["traversal_ns"] == 0:
            raise ValueError("missing traversal duration")


def batch(root, env):
    run = subprocess.run([BINARY, root, "--message-format=json"],
                         capture_output=True, env=env, timeout=180)
    if run.returncode not in (0, 1, 3):
        raise ValueError(("batch exit status", run.returncode))
    return run.stdout, run.stderr


def served(root, source, cases, env):
    with (root.parent / "serve.stderr").open("w+b") as stderr, subprocess.Popen(
        [BINARY, root, "--serve", "--message-format=json"],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr, env=env,
    ) as child:
        try:
            for text, expected in cases:
                source.write_text(text)
                child.stdin.write(b"scan\n")
                child.stdin.flush()
                actual = response(child.stdout, 180)
                if json.loads(actual) != json.loads(expected):
                    raise ValueError("served report differs from fresh batch")
            child.stdin.close()
            if child.wait(timeout=180) not in (0, 1, 3) or child.stdout.read():
                raise ValueError("unexpected server exit or trailing output")
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
        stderr.seek(0)
        return stderr.read()


def measure(root, clean_env, metric_env, baseline):
    command = [BINARY, root, "--message-format=json"]
    disabled = "disabled"
    enabled = "enabled"
    samples = []
    for state in (disabled, enabled, enabled, disabled, disabled, enabled):
        env = metric_env if state == enabled else clean_env
        run, wall_seconds = timed_command(command, root, env)
        if run.returncode not in (0, 1, 3) or run.stdout != baseline:
            raise ValueError(("timed scan differs from baseline", state, run.returncode))
        stats = usage(run.stderr.decode())
        samples.append(dict(metrics=state, wall_seconds=wall_seconds,
                            peak_rss_bytes=stats["max_rss_bytes"]))
    print(json.dumps({"scanner_metrics_smoke": samples}, sort_keys=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--measure", action="store_true", help="also record three isolated samples per mode")
    args = parser.parse_args()
    with TemporaryDirectory() as temporary:
        root = package(Path(temporary))
        (root / "main.rs").write_text("mod first;\nmod second;\nfn main() {}\n")
        source = root / "first.rs"
        source.write_text(BASELINE)
        (root / "second.rs").write_text(BASELINE)
        clean_env = dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true")
        clean_env.pop("WHIPPY_METRICS", None)
        metric_env = dict(clean_env, WHIPPY_METRICS="1")

        baseline, plain_stderr = batch(root, clean_env)
        measured, measured_stderr = batch(root, metric_env)
        if measured != baseline or PREFIX in plain_stderr:
            raise ValueError("metrics changed the report or appeared without opt-in")
        counters(measured_stderr, [(3, 3, 2, 2, 1)], root)
        source.write_text(EDITED)
        edited, _ = batch(root, clean_env)
        source.write_text(MALFORMED)
        malformed, _ = batch(root, clean_env)
        if json.loads(malformed) == json.loads(edited):
            raise ValueError("malformed fixture did not change the report")

        cases = [(BASELINE, baseline), (BASELINE, baseline), (EDITED, edited),
                 (BASELINE, baseline), (MALFORMED, malformed)]
        expected = [(3, 3, 2, 2, 1), (3, 3, 0, 0, 3), (3, 3, 1, 1, 2),
                    (3, 3, 0, 0, 3), (3, 3, 1, 0, 2)]
        counters(served(root, source, cases, metric_env), expected, root)
        if args.measure:
            source.write_text(BASELINE)
            measure(root, clean_env, metric_env, baseline)
        if (root / "target").exists():
            raise ValueError("unexpected build output")
        print("Scanner counters and complete reports matched batch and served controls.")


if __name__ == "__main__":
    main()
