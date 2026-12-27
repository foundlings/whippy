"""Check paired semantic cache entries against a workspace with two cfg modes."""
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

from mode_requests import check_requests

scratch = Path("scratch")
scratch.mkdir(exist_ok=True)
root = Path(tempfile.mkdtemp(dir=scratch, prefix="mode-cache.")).resolve()
cache = root / "cache"
source = root / "src"
source.mkdir()
(root / "Cargo.toml").write_text(
    '[workspace]\n[package]\nname="mode_cache"\nversion="0.1.0"\nedition="2024"\n'
)
(source / "lib.rs").write_text("#[cfg(not(test))]\nmod normal;\n#[cfg(test)]\nmod testing;\n")
(source / "normal.rs").write_text(
    "#![deny(clippy::unwrap_used)]\npub fn read(value: Option<u8>) -> u8 { value.unwrap() }\n"
)
(source / "testing.rs").write_text(
    '#![deny(clippy::expect_used)]\npub fn read(value: Option<u8>) -> u8 { value.expect("test") }\n'
)
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)

env = dict(os.environ, WHIPPY_CACHE_DIR=str(cache), WHIPPY_TRACE="1", CARGO_NET_OFFLINE="true")
phases = ("semantic cache fingerprint", "semantic cache hit",
          "switched to normal crate graph", "switched to test crate graph")
expected_sites = Counter({
    ("clippy::unwrap_used", "src/normal.rs", 2, "normal"): 1,
    ("clippy::expect_used", "src/testing.rs", 2, "test"): 1,
})
failures = []


def run(label, expected, *, cached=True):
    process = subprocess.run(
        ["target/release/whippy", root, "--message-format=json"],
        env=dict(env, WHIPPY_CACHE_DIR=str(cache) if cached else ""), capture_output=True
    )
    trace = process.stderr.decode()
    (root / f"{label}.trace").write_text(trace)
    (root / f"{label}.json").write_bytes(process.stdout)
    report = json.loads(process.stdout)
    statuses = {"findings": 1, "incomplete": 3}
    if process.returncode != statuses.get(report["outcome"]):
        raise ValueError((label, process.returncode, report["outcome"], trace))
    sites = Counter((d["code"], d["path"], d["line"], d["mode"])
                    for d in report["diagnostics"])
    if sites != expected_sites:
        failures.append((label, "diagnostics", sites))
    counted = Counter(re.findall(r"^trace ([^:]+):", trace, re.MULTILINE))
    actual = tuple(counted[name] for name in phases)
    print(label, dict(zip(phases, actual)), root, flush=True)
    if actual != expected:
        failures.append((label, "trace counts", actual, expected))
    return process.stdout


cold = run("cold", (1, 0, 0, 1))
entries = {path.name: path for path in cache.glob("*.answers")}
if set(entries) != {"normal.answers", "test.answers"}:
    raise ValueError(entries)
normal, testing = entries["normal.answers"], entries["test.answers"]
normal_bytes, test_bytes = normal.read_bytes(), testing.read_bytes()
if normal_bytes == test_bytes or any(not 32 < len(data) <= 16 * 1024**2
                                     for data in (normal_bytes, test_bytes)):
    raise ValueError("expected distinct bounded entries")

warm = run("warm", (1, 2, 0, 0))
testing.write_bytes(normal_bytes)
replaced_test = run("replaced-test", (1, 1, 0, 1))
if normal.read_bytes() != normal_bytes or testing.read_bytes() != test_bytes:
    failures.append("replacing the test entry disturbed the normal entry or failed to rebuild")
normal.write_bytes(b"truncated")
damaged_normal = run("damaged-normal", (1, 1, 0, 0))
if normal.read_bytes() != normal_bytes or testing.read_bytes() != test_bytes:
    failures.append("damaging the normal entry disturbed the test entry or failed to rebuild")

disabled = run("disabled", (0, 0, 0, 1), cached=False)
if any(report != cold for report in (warm, replaced_test, damaged_normal, disabled)):
    failures.append("scan JSON changed across cache states")
if failures:
    raise ValueError(failures)

check_requests(root)
