"""Validate complete reports, semantic batch counters and latency distributions."""
from collections import Counter
import json
import math
import os
import selectors
import subprocess
import time

from benchmark import canonical_json, parse_time_output
from nagz_differential import require_whippy_status

METRIC = "whippy.semantic.v1 "
MODES = {"normal", "test"}
LINT = "clippy::unwrap_used"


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


def compare_served(binary, root, cache, source, edits, *, clippy=False, profile=None, options=()):
    """Compare each complete served report to the corresponding clean result."""
    if clippy and profile is not None:
        raise ValueError("select one served compatibility profile")
    profile = "clippy" if clippy else profile
    flags = [f"--compat={profile}"] if profile else []
    with subprocess.Popen([binary, root, *flags, *options, "--serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          env=dict(os.environ, WHIPPY_CACHE_DIR=str(cache))) as child:
        try:
            for text, report in edits:
                source.write_text(text)
                child.stdin.write(b"scan\n")
                child.stdin.flush()
                if json.loads(response(child.stdout, 180)) != report:
                    raise ValueError("served report differed from clean scan")
            child.stdin.close()
            final = edits[-1][1]
            actual = child.wait(timeout=180)
            if child.stdout.read():
                raise ValueError("unexpected trailing serve output")
            require_whippy_status(actual, final, profile=bool(profile))
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()

def batches(output, modes=MODES):
    seen = {}
    for line in output.splitlines():
        if not line.startswith(METRIC):
            continue
        row = json.loads(line.removeprefix(METRIC))
        mode = row["mode"]
        if mode not in modes or mode in seen:
            raise ValueError(("unexpected semantic batch", row))
        access = row["access"]
        if access not in {"hit", "partial", "miss", "disabled", "read_error"}:
            raise ValueError(("unknown semantic cache result", access))
        for key in ("packages", "queries", "questions", "reused"):
            if type(row[key]) is not int or row[key] < 0:
                raise ValueError(("invalid metric", key, row[key]))
        if not 0 < row["packages"] <= row["queries"] <= row["questions"]:
            raise ValueError(("invalid batch sizes", row))
        if access == "partial":
            if row["queries"] < 2 or not 0 < row["reused"] < row["questions"]:
                raise ValueError(("inconsistent partial reuse", row))
        elif row["reused"] != (row["questions"] if access == "hit" else 0):
            raise ValueError(("inconsistent reuse", row))
        seen[mode] = row
    if seen.keys() != modes:
        raise ValueError(("missing semantic batches", modes - seen.keys()))
    return seen


def usage(output):
    data = parse_time_output(output)
    for key in ("cpu_user_seconds", "cpu_system_seconds", "max_rss_bytes"):
        value = data.get(key)
        if value is None or value < 0 or not math.isfinite(value):
            raise ValueError(("invalid resource metric", key, value))
    if data["max_rss_bytes"] == 0:
        raise ValueError("empty peak RSS")
    return data


def distribution(values):
    if not values or any(type(v) not in (int, float) or not math.isfinite(v) or v < 0
                         for v in values):
        raise ValueError("expected finite, nonnegative observations")
    ordered = sorted(values)
    return {"samples": len(values), **{
        f"p{p}": ordered[math.ceil(p * len(ordered) / 100) - 1] for p in (50, 95, 99)
    }}


def require_questions(evidence, expected):
    actual = {path: Counter(fact["ask"]["want"] for fact in facts)
              for path, facts in evidence.items()}
    required = {path: Counter(names) for path, names in expected.items()}
    if actual != required:
        raise ValueError(("question kinds by file", required, actual))


def checked_report(raw, *, status, consumers, custom, independent_unwrap=True):
    report = json.loads(raw)
    # A streaming request has no process status until the session closes.
    if (status is not None and status != 1) or report["outcome"] != "findings":
        raise ValueError(("unexpected scan result", status, report["outcome"]))
    if not report["evidence"] or not report["coverage"] or not isinstance(
            report["configuration_gaps"], list):
        raise ValueError("expected evidence, coverage and explicit gaps")
    expected = Counter([
        ("independent/src/checks.rs", "clippy::expect_used", 2, 37, "test", "error"),
    ])
    if independent_unwrap:
        expected[("independent/src/lib.rs", LINT, 2, 36, "normal", "error")] += 1
    if not custom:
        expected.update((f"user{i}/src/lib.rs", LINT, 2, 23, "normal", "error")
                        for i in range(consumers))
    actual = Counter((d["path"], d["code"], d["line"], d["column"], d["mode"], d["severity"])
                     for d in report["diagnostics"])
    if actual != expected:
        raise ValueError(("missing", expected - actual, "extra", actual - expected))
    return canonical_json(raw)


def same_report(reference, observed, label):
    if reference != observed:
        left, right = json.loads(reference), json.loads(observed)
        changed = [key for key in sorted(left.keys() | right.keys())
                   if key not in left or key not in right or left[key] != right[key]]
        raise ValueError(("clean comparison failed", label, changed))
