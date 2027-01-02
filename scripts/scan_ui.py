"""Scan the ordinary indexed Clippy UI cases offline with Whippy."""
import argparse
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile
import time

from clippy_index import load_index, validate
from clippy_tree import CACHE, INDEX, decode, verify
from replay_binaries import require_worker, scanner_pair
from replay_directory import replay_directory
from ui_measure import REPORT, RESULTS, decode_runs, encode, summarize
from ui_scan import attempt, compare, isolate_auxiliary, prepare
from ui_workspace import check_output

BATCH = 32
FLAGS = ["--compat=clippy", "-Dwarnings", "--message-format=json"]


def references():
    rows = load_index()
    validate(rows)
    sites = [s for r in rows if r.path.startswith("ui/") for s in r.sites]
    if (len(sites), len({s.path for s in sites}), len({s.lint for s in sites})) != (10491, 949, 752):
        raise ValueError("expected the complete ordinary indexed UI set")
    return sites


def scan(paths, root, binary):
    directory = Path(tempfile.mkdtemp(dir=root, prefix="batch."))
    output = directory / "metadata"
    output.mkdir()
    requirements = prepare(CACHE, directory, paths)
    start = time.time_ns()
    with (directory / "report.json").open("wb") as stdout, (directory / "stderr").open("wb") as stderr:
        process = subprocess.Popen(
            [binary, directory, *FLAGS], stdout=stdout, stderr=stderr,
            # A Cargo target-info probe can seed old dependency objects before any build.
            env=dict(os.environ, WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true",
                     KACHE_SEED_NEW_TARGETS="0",
                     WHIPPY_THREADS="2", RAYON_NUM_THREADS="2", CARGO_TARGET_DIR=str(output.resolve())),
            start_new_session=True)
        try:
            status = process.wait(timeout=300)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
            raise
    check_output(directory, output, start)
    if any(f.suffix in {".rlib", ".rmeta", ".o", ".dylib", ".so", ".dll"} for f in output.rglob("*")):
        raise ValueError(f"unexpected build products in {directory}")
    print(f"{directory.name} {len(paths)} cases from {paths[0]}, exit {status}", flush=True)
    report = json.loads((directory / "report.json").read_bytes())
    require_worker(report)
    receipt = attempt(paths, status, report)
    if receipt["outcome"] == "failed" and len(paths) > 1:
        mid = len(paths) // 2
        yield from scan(paths[:mid], root, binary)
        yield from scan(paths[mid:], root, binary)
        return
    yield dict(receipt, requirements=dict(requirements))


def run(sites, *, keep=False):
    verify(CACHE, decode(INDEX.read_text()))
    paths = sorted({s.path for s in sites})
    with replay_directory("scan.", keep=keep) as root:
        runs = []
        with (scanner_pair(Path("target/release/whippy"), root) as (binary, digests),
              (root / "observed.jsonl").open("w") as stream):
            print("Replay binaries", json.dumps(digests, sort_keys=True), flush=True)
            for start in range(0, len(paths), BATCH):
                for group in isolate_auxiliary(CACHE, paths[start:start + BATCH]):
                    for row in scan(group, root, binary):
                        runs.append(row)
                        print(json.dumps(row, sort_keys=True, separators=(",", ":")), file=stream, flush=True)
    return runs


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    for name in ("scan", "write", "verify", "check"):
        action.add_argument(f"--{name}", action="store_true")
    parser.add_argument("--keep-replay", action="store_true",
                        help="print and retain the staged directory for inspection")
    args = parser.parse_args()
    if args.check and args.keep_replay:
        parser.error("--check reads saved observations and creates no replay")
    expected = references()
    runs = decode_runs(RESULTS.read_text()) if args.check else run(expected, keep=args.keep_replay)
    score = compare(expected, runs)
    print({key: value.total() for key, value in vars(score).items()})
    if args.scan:
        return
    records = encode(runs)
    docs = summarize(expected, runs)
    if args.write:
        RESULTS.write_text(records)
        REPORT.write_text(docs)
    elif records != RESULTS.read_text() or docs != REPORT.read_text():
        raise ValueError("broad UI comparison changed, review observations and report")


if __name__ == "__main__":
    main()
