"""Measure a served private-body edit on the pinned public Syn source tree."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import tomllib

SCRIPT_DIR = Path(__file__).resolve().parent
if not (SCRIPT_DIR / "benchmark.py").is_file():
    SCRIPT_DIR = next(parent / "scripts" for parent in SCRIPT_DIR.parents
                      if (parent / "scripts/benchmark.py").is_file())
sys.path.insert(0, str(SCRIPT_DIR))

from benchmark import cache_size
from edit_observations import response, same_report, usage
from nagz_differential import require_whippy_status

SYN_REVISION = "97ec37dda8a893a460066da694fd1eb7cb30538a"
SYN_LOCK_SHA256 = "a520598f761ea734d76b2f256a5a44d5116018c3b5ea86ee6aee8f6c00e83b77"
SCANNER_PREFIX = "whippy.scanner.v1 "
COUNT_FIELDS = ("source_visits", "reads", "parse_attempts", "fact_extractions", "cache_hits")
TIME_FIELDS = ("traversal_ns", "read_hash_ns", "parse_ns", "fact_extraction_ns")
FUNCTION_HEADER = "fn tokens_to_parse_buffer(tokens: &TokenBuffer) -> ParseBuffer {"
ORIGINAL_BODY = """    let scope = Span::call_site();
    let cursor = tokens.begin();
    let unexpected = Rc::new(Cell::new(Unexpected::None));
    new_parse_buffer(scope, cursor, unexpected)
"""
EDITED_BODY = ORIGINAL_BODY.replace("Span::call_site()", "Span::mixed_site()")


def sha256(path):
    digest = hashlib.sha256()
    with Path(path).open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def verify_digest(path, expected, label):
    actual = sha256(path)
    if actual != expected.lower():
        raise ValueError((label, "sha256 mismatch", expected, actual))
    return actual


def find_syn_source(explicit=None):
    if explicit is not None:
        candidates = [Path(explicit).expanduser().resolve()]
    else:
        candidates = sorted((Path.home() / ".cargo/registry/src").glob("*/syn-3.0.10"))
    if len(candidates) != 1 or not candidates[0].is_dir():
        raise ValueError(("expected exactly one published syn-3.0.10 source", candidates))
    return candidates[0]


def verify_syn_source(source):
    manifest = source / "Cargo.toml"
    lock = source / "Cargo.lock"
    parse = source / "src/parse.rs"
    vcs = source / ".cargo_vcs_info.json"
    if not all(path.is_file() for path in (manifest, lock, parse, vcs)):
        raise ValueError(("incomplete published Syn source", str(source)))
    text = manifest.read_text()
    if '[package]' not in text or 'name = "syn"' not in text or 'version = "3.0.10"' not in text:
        raise ValueError("Syn source manifest does not identify version 3.0.10")
    metadata = json.loads(vcs.read_text())
    revision = metadata.get("git", {}).get("sha1")
    if revision != SYN_REVISION or metadata.get("path_in_vcs") != "":
        raise ValueError(("published Syn revision mismatch", SYN_REVISION, revision))
    digest = verify_digest(lock, SYN_LOCK_SHA256, "Syn Cargo.lock")
    return {"revision": revision, "source": str(source), "lock_sha256": digest}


def scanner_record(stderr, workspace):
    rows = [line for line in stderr.splitlines() if line.startswith(SCANNER_PREFIX)]
    if len(rows) != 1:
        raise ValueError(("scanner metric record count", 1, len(rows)))
    raw = rows[0].removeprefix(SCANNER_PREFIX)
    if os.fsdecode(workspace) in raw:
        raise ValueError("scanner metrics unexpectedly contain a workspace path")
    value = json.loads(raw)
    for field in COUNT_FIELDS:
        if type(value.get(field)) is not int or value[field] < 0:
            raise ValueError(("invalid scanner counter", field, value.get(field)))
    for field in TIME_FIELDS:
        if type(value.get(field)) is not int or value[field] < 0:
            raise ValueError(("invalid scanner duration", field, value.get(field)))
    if value["traversal_ns"] == 0:
        raise ValueError("scanner traversal duration is zero")
    return value


def environment(cache):
    env = dict(os.environ, WHIPPY_CACHE_DIR=str(cache), WHIPPY_METRICS="1",
               WHIPPY_THREADS="4", RAYON_NUM_THREADS="4", CARGO_NET_OFFLINE="true", LC_ALL="C")
    env.pop("WHIPPY_TRACE", None)
    return env


def timed(command):
    return ["/usr/bin/time", "-l" if platform.system() == "Darwin" else "-v", *command]


def run_clean(command, workspace, source, state, label, output, timeout):
    source.write_bytes(state)
    process = subprocess.run(timed([*command, str(workspace), "--message-format=json"]),
                             capture_output=True, env=environment(""), timeout=timeout, check=False)
    (output / f"clean-{label}.json").write_bytes(process.stdout)
    (output / f"clean-{label}.stderr").write_bytes(process.stderr)
    if process.returncode not in (0, 1, 3):
        raise ValueError(("clean reference failed", label, process.returncode))
    validate_exit(process.returncode, process.stdout)
    metrics = scanner_record(process.stderr.decode(errors="replace"), workspace)
    return process.stdout, metrics


def state_report(raw, reference, label):
    same_report(reference, raw, label)
    report = json.loads(raw)
    return {"outcome": report.get("outcome"), "diagnostics": len(report.get("diagnostics", [])),
            "coverage_records": len(report.get("coverage", [])),
            "configuration_gaps": len(report.get("configuration_gaps", []))}


def validate_exit(status, raw):
    require_whippy_status(status, json.loads(raw))


def stage_input(source, content):
    if source.read_bytes() != content:
        source.write_bytes(content)


def check_phases(phases):
    if phases != ["seed", "no-change", "body-edit", "reversal"]:
        raise ValueError(("unexpected phase order", phases))


def request(child, phase, root, provider, source_bytes, reference, output, timeout, previous):
    stage_input(provider, source_bytes)
    started = time.perf_counter_ns()
    child.stdin.write(b"scan\n")
    child.stdin.flush()
    raw = response(child.stdout, timeout)
    elapsed_ms = (time.perf_counter_ns() - started) / 1_000_000
    (output / f"{phase}.json").write_bytes(raw)
    with (output / "session.stderr").open("rb") as log:
        log.seek(previous)
        segment = log.read()
        next_position = log.tell()
    counters = scanner_record(segment.decode(errors="replace"), root)
    summary = state_report(raw, reference, phase)
    return {"phase": phase, "elapsed_ms": elapsed_ms, "scanner": counters,
            "report": summary}, next_position


def verify_artifact_guard(root, lock_digest):
    if sha256(root / "Cargo.lock") != lock_digest:
        raise ValueError("disposable Syn Cargo.lock changed")
    targets = [path for path in root.rglob("target") if path.is_dir()]
    if targets:
        raise ValueError(("unexpected inspected build artifact directory", [str(p) for p in targets]))


def run_pair(args, source_root, binary, worker, source_lock_digest, baseline_source,
             edited_source, baseline_report, edited_report, index, output):
    output.mkdir()
    root = output / "syn"
    shutil.copytree(source_root, root, ignore=shutil.ignore_patterns("target", ".git"))
    parse_path = root / "src/parse.rs"
    provider = parse_path
    lock_digest = verify_digest(root / "Cargo.lock", SYN_LOCK_SHA256, "copied Syn Cargo.lock")
    if lock_digest != source_lock_digest:
        raise ValueError("copied Syn Cargo.lock differs from source")
    verify_artifact_guard(root, lock_digest)
    cache = output / "cache"
    cache.mkdir()
    log_path = output / "session.stderr"
    command = [str(binary)]
    phases = []
    previous = 0
    with log_path.open("wb") as log:
        with subprocess.Popen(timed([*command, str(root), "--message-format=json", "--serve"]),
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log,
                              env=environment(cache), start_new_session=True) as child:
            try:
                # Seed scanner state and the disk cache before the measured no-change request.
                warm, previous = request(child, "seed", root, provider, baseline_source, baseline_report,
                                         output, args.timeout, previous)
                steady, previous = request(child, "no-change", root, provider, baseline_source, baseline_report,
                                           output, args.timeout, previous)
                body, previous = request(child, "body-edit", root, provider, edited_source, edited_report,
                                         output, args.timeout, previous)
                reversal, previous = request(child, "reversal", root, provider, baseline_source, baseline_report,
                                             output, args.timeout, previous)
                phases.extend((steady, body, reversal))
                check_phases([row["phase"] for row in [warm, *phases]])
                child.stdin.close()
                status = child.wait(timeout=args.timeout)
                validate_exit(status, baseline_report)
                if child.stdout.read():
                    raise ValueError(("unexpected served exit or trailing output", status))
            finally:
                if child.poll() is None:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait()
    session_usage = usage(log_path.read_text(errors="replace"))

    # Seed a separate disk cache with the unchanged source, then edit under a new process.
    fresh_cache = output / "fresh-cache"
    fresh_cache.mkdir()
    stage_input(provider, baseline_source)
    seed = subprocess.run(timed([*command, str(root), "--message-format=json"]),
                          capture_output=True, env=environment(fresh_cache),
                          timeout=args.timeout, check=False)
    (output / "fresh-seed.stderr").write_bytes(seed.stderr)
    (output / "fresh-seed.json").write_bytes(seed.stdout)
    validate_exit(seed.returncode, seed.stdout)
    same_report(baseline_report, seed.stdout, "fresh disk-cache seed")
    seed_counters = scanner_record(seed.stderr.decode(errors="replace"), root)
    seeded_bytes = cache_size(fresh_cache)
    if not seeded_bytes:
        raise ValueError("baseline produced no disk cache")
    # This process has not seen the edited source and has only the baseline cache entry.
    provider.write_bytes(edited_source)
    fresh_log = output / "fresh-edit.stderr"
    start = time.perf_counter_ns()
    fresh = subprocess.run(timed([*command, str(root), "--message-format=json"]),
                           capture_output=True, env=environment(fresh_cache), timeout=args.timeout, check=False)
    fresh_elapsed_ms = (time.perf_counter_ns() - start) / 1_000_000
    fresh_log.write_bytes(fresh.stderr)
    (output / "fresh-edit.json").write_bytes(fresh.stdout)
    validate_exit(fresh.returncode, fresh.stdout)
    fresh_counters = scanner_record(fresh.stderr.decode(errors="replace"), root)
    fresh_usage = usage(fresh.stderr.decode(errors="replace"))
    fresh_summary = state_report(fresh.stdout, edited_report, "fresh seeded-cache edit")
    same_report(body_bytes(output), fresh.stdout, "fresh process edit")
    verify_artifact_guard(root, SYN_LOCK_SHA256)
    return {"sample": index, "lock_sha256": lock_digest, "warmup": warm, "requests": phases,
            "fresh_seeded_cache_edit": {"elapsed_ms": fresh_elapsed_ms,
                                        "scanner": fresh_counters, "report": fresh_summary,
                                        "process_usage": fresh_usage,
                                        "cache_bytes": cache_size(fresh_cache),
                                        "seed_cache_bytes": seeded_bytes, "seed_scanner": seed_counters},
            "worker_sha256": sha256(worker),
            "served_process": session_usage}


def body_bytes(output):
    return (output / "body-edit.json").read_bytes()


def staging_parent(requested):
    # Cargo walks ancestors of the copied package looking for a workspace.
    parent = (requested if requested is not None else Path(tempfile.gettempdir())).expanduser().resolve()
    for directory in (parent, *parent.parents):
        manifest = directory / "Cargo.toml"
        if manifest.is_file() and "workspace" in tomllib.loads(manifest.read_text()):
            raise ValueError(f"choose --scratch outside the workspace at {manifest}")
    return parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True, help="reviewed release whippy binary")
    parser.add_argument("--worker", type=Path, help="matching reviewed release worker binary")
    parser.add_argument("--binary-sha256", required=True)
    parser.add_argument("--worker-sha256", required=True)
    parser.add_argument("--syn-source", type=Path, help="published syn-3.0.10 source directory")
    parser.add_argument("--samples", type=int, default=3)
    parser.add_argument("--timeout", type=int, default=600)
    parser.add_argument("--scratch", type=Path,
                        help="output parent outside Cargo workspaces (default: system temporary directory)")
    args = parser.parse_args()
    if args.samples != 3 or args.timeout <= 0:
        parser.error("the pinned protocol requires exactly three samples and a positive timeout")
    binary = args.binary.expanduser().resolve()
    worker = args.worker.expanduser().resolve() if args.worker else binary.with_name("whippy-worker")
    if not binary.is_file() or not worker.is_file():
        parser.error("scanner and matching worker binaries must both exist")
    if worker != binary.with_name("whippy-worker"):
        parser.error("the scanner launches the sibling whippy-worker binary")
    verify_digest(binary, args.binary_sha256, "whippy binary")
    verify_digest(worker, args.worker_sha256, "whippy-worker binary")
    source_root = find_syn_source(args.syn_source)
    source_info = verify_syn_source(source_root)
    original = (source_root / "src/parse.rs").read_bytes()
    edited = edit_private_body_bytes(original)
    if edited == original:
        parser.error("private body edit produced no source change")
    args.scratch = staging_parent(args.scratch)
    args.scratch.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="syn-edits.", dir=args.scratch)).resolve()
    print(output, flush=True)
    source_parse = (source_root / "src/parse.rs").read_bytes()
    edited_source = edit_private_body_bytes(source_parse)
    if edited_source != edited:
        raise ValueError("staged private body edit no longer matches the published source")
    baseline = source_parse
    # Keep source and pristine registry files immutable; only run_pair edits disposable copies.
    clean_root = output / "clean-source"
    shutil.copytree(source_root, clean_root, ignore=shutil.ignore_patterns("target", ".git"))
    clean_file = clean_root / "src/parse.rs"
    clean_baseline, baseline_metrics = run_clean([str(binary)], clean_root, clean_file,
                                                 baseline, "baseline", output, args.timeout)
    clean_edited, edited_metrics = run_clean([str(binary)], clean_root, clean_file,
                                             edited_source, "edited", output, args.timeout)
    verify_artifact_guard(clean_root, SYN_LOCK_SHA256)
    results = []
    for index in range(3):
        pair = run_pair(args, source_root, binary, worker, source_info["lock_sha256"],
                        baseline, edited_source, clean_baseline, clean_edited,
                        index + 1, output / f"sample-{index + 1}")
        results.append(pair)
        print(f"verified paired sample {index + 1}/3", flush=True)
    verify_digest(binary, args.binary_sha256, "whippy binary after scans")
    verify_digest(worker, args.worker_sha256, "whippy-worker binary after scans")
    replay_command = ["python3", "scripts/benchmark-syn-edits.py",
                      "--binary", str(binary), "--worker", str(worker),
                      "--binary-sha256", args.binary_sha256,
                      "--worker-sha256", args.worker_sha256,
                      "--syn-source", str(source_root), "--samples", "3",
                      "--timeout", str(args.timeout), "--scratch", str(args.scratch.resolve())]
    report = {"expected_whippy_revision": "671e50ac22708b86b722a053676ef9efef5843bc",
              "command": replay_command[0:2], "replay_command": replay_command,
              "source": source_info, "binary": {"path": str(binary), "sha256": args.binary_sha256},
              "worker": {"path": str(worker), "sha256": args.worker_sha256},
              "samples_required": 3, "clean_reference_scanner": {"baseline": baseline_metrics,
                                                                   "edited": edited_metrics},
              "runs": results, "output": str(output),
              "units": {"elapsed_ms": "milliseconds", "cpu_seconds": "seconds",
                        "max_rss_bytes": "bytes"}}
    (output / "results.json").write_text(json.dumps(report, sort_keys=True, indent=2) + "\n")
    print(json.dumps(report, sort_keys=True, indent=2))


def edit_private_body_bytes(source_bytes):
    text = source_bytes.decode()
    header_count = text.count(FUNCTION_HEADER)
    if header_count != 1:
        raise ValueError(("private tokens_to_parse_buffer function count", 1, header_count))
    start = text.index(FUNCTION_HEADER) + len(FUNCTION_HEADER)
    end = text.find("\n}", start)
    if end < 0:
        raise ValueError("private tokens_to_parse_buffer function body is incomplete")
    actual = text[start:end + 1]
    if actual != "\n" + ORIGINAL_BODY:
        raise ValueError(("private tokens_to_parse_buffer body mismatch", repr("\n" + ORIGINAL_BODY), repr(actual)))
    return (text[:start] + "\n" + EDITED_BODY + text[end + 1:]).encode()


if __name__ == "__main__":
    main()
