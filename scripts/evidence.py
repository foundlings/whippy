"""Check completeness before reporting per-lint comparisons."""
from collections import Counter, defaultdict
from pathlib import Path
import tomllib

KEYS = ("found", "missed", "false")


def checked(counts):
    if set(counts) != set(KEYS) or any(type(v) is not int or v < 0 for v in counts.values()):
        raise ValueError(f"invalid counts {counts}")
    return counts


def validate(row, scores):
    if row["status"] == "exact":
        if not sum(checked(s)["found"] for s in scores) or any(
                s["missed"] or s["false"] for s in scores):
            raise ValueError(f"insufficient evidence for {row['name']}")
    elif row["status"] not in {"partial", "unsupported"} or not row.get("gap", "").strip():
        raise ValueError(f"missing status or gap for {row['name']}")


def totals(expected, reports):
    pending = dict(expected)
    result = defaultdict(Counter)
    for report in reports:
        for log, scores in report["logs"].items():
            observed = sum(checked(c)["found"] + c["missed"] for c in scores.values())
            if not observed or pending.pop(log, None) != observed:
                raise ValueError(f"unexpected or incomplete log {log}")
            for lint, counts in scores.items():
                result[lint].update(counts)
    if pending:
        raise ValueError(f"missing captures {sorted(pending)}")
    return result


def workspace_names():
    config = Path("Cargo.toml")
    policy = tomllib.loads(config.read_text())["workspace"]["lints"]
    return set(policy["rust"]) | {"clippy::" + name for name in policy["clippy"]}
