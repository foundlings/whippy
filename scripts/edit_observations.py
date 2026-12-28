"""Validate complete reports, semantic batch counters and latency distributions."""
from collections import Counter
import json
import math

from benchmark import canonical_json, parse_time_output

METRIC = "whippy.semantic.v1 "
MODES = {"normal", "test"}
LINT = "clippy::unwrap_used"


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
        if access not in {"hit", "miss", "disabled", "read_error"}:
            raise ValueError(("unknown semantic cache result", access))
        for key in ("packages", "queries", "questions", "reused"):
            if type(row[key]) is not int or row[key] < 0:
                raise ValueError(("invalid metric", key, row[key]))
        if not 0 < row["packages"] <= row["queries"] <= row["questions"]:
            raise ValueError(("invalid batch sizes", row))
        if row["reused"] != (row["questions"] if access == "hit" else 0):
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


def checked_report(raw, *, status, consumers, custom):
    report = json.loads(raw)
    if status != 1 or report["outcome"] != "findings":
        raise ValueError(("unexpected scan result", status, report["outcome"]))
    if not report["evidence"] or not report["coverage"] or not isinstance(
            report["configuration_gaps"], list):
        raise ValueError("expected evidence, coverage and explicit gaps")
    users = ["independent"] + ([] if custom else [f"user{i}" for i in range(consumers)])
    expected = Counter((f"{user}/src/lib.rs", "error") for user in users)
    actual = Counter((d["path"], d["severity"]) for d in report["diagnostics"] if d["code"] == LINT)
    if actual != expected:
        raise ValueError(("missing", expected - actual, "extra", actual - expected))
    return canonical_json(raw)


def same_report(reference, observed, label):
    if reference != observed:
        left, right = json.loads(reference), json.loads(observed)
        changed = [key for key in sorted(left.keys() | right.keys())
                   if key not in left or key not in right or left[key] != right[key]]
        raise ValueError(("clean comparison failed", label, changed))
