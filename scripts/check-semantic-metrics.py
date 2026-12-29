"""Verify opt-in semantic counts without using elapsed time as a correctness gate."""
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import METRIC, batches, checked_report, same_report
from edit_workspace import generate


def scan(root, cache, access):
    env = dict(os.environ, WHIPPY_CACHE_DIR=str(cache), CARGO_NET_OFFLINE="true")
    if access:
        env["WHIPPY_METRICS"] = "1"
    else:
        env.pop("WHIPPY_METRICS", None)
    result = subprocess.run(["target/release/whippy", root, "--message-format=json", "--evidence"],
                            capture_output=True, env=env, timeout=150)
    report = checked_report(result.stdout, status=result.returncode, consumers=1, custom=False)
    if access:
        stderr = result.stderr.decode()
        metrics = batches(stderr)
        if any(str(root.parent) in line for line in stderr.splitlines() if line.startswith(METRIC)):
            raise ValueError("semantic metrics contain a checkout path")
        if access == "read_error" and "semantic cache write failed" not in stderr:
            raise ValueError("missing write error")
        if any(row["access"] != access for row in metrics.values()):
            raise ValueError((access, metrics))
        expected_write = {"miss": "written", "hit": "full_hit", "disabled": "disabled",
                          "read_error": "error"}[access]
        writes = {mode: row.get("write") for mode, row in metrics.items()}
        if any(outcome != expected_write for outcome in writes.values()):
            raise ValueError(("semantic cache write outcomes", expected_write, writes))
    elif METRIC.encode() in result.stderr:
        raise ValueError("unexpected metrics by default")
    return report


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    root = Path(directory).resolve() / "workspace"
    generate(root, 1, 0)
    cache = root.parent / "cache"
    cold = scan(root, cache, "miss")
    for store, state in [(cache, "hit"), ("", "disabled"), ("", None)]:
        same_report(cold, scan(root, store, state), state)
    blocked = root.parent / "unwritable"
    names = [entry.name for entry in cache.glob("*.answers")]
    if not names:
        raise ValueError("no answer shards")
    for name in names:
        (blocked / name).mkdir(parents=True)
    same_report(cold, scan(root, blocked, "read_error"), "read_error")
    if not all((blocked / name).is_dir() for name in names):
        raise ValueError("failed write replaced a cache destination")
    if (root / "target").exists():
        raise ValueError("unexpected build artifacts")
    print("semantic batch counters checked on cold, warm, disabled and uninstrumented scans")
