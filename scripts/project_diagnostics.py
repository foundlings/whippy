"""Extract comparable primary starts. Keep raw messages, replacements and paths private."""
from collections import Counter
from dataclasses import dataclass, field
import json
from pathlib import Path
import re

from oracle import Site
from project_edits import cargo_groups, scan_groups

LEVELS = ("warning", "error")
MODES = ("normal", "test")


@dataclass
class Evidence:
    sites: Counter = field(default_factory=Counter)
    edits: Counter = field(default_factory=Counter)
    groups: Counter = field(default_factory=Counter)
    multi: Counter = field(default_factory=Counter)
    primary_sequences: Counter = field(default_factory=Counter)
    unlocated: Counter = field(default_factory=Counter)
    issues: Counter = field(default_factory=Counter)


def identifier(value):
    if not isinstance(value, str) or not re.fullmatch(r"(?:clippy::)?[a-z][a-z0-9_]*|E[0-9]{4}", value):
        raise ValueError("invalid diagnostic code or category")
    return value


def relative(raw, root):
    if not isinstance(raw, str) or not raw:
        raise ValueError("missing primary source")
    path = Path(raw)
    if ".." in path.parts or raw.startswith("<"):
        return None
    if path.is_absolute():
        if not path.is_relative_to(root):
            return None
        path = path.relative_to(root)
    return path.as_posix() if path.parts else None


def anchor(name, path, line, column, target, mode, level):
    if (type(line) is not int or type(column) is not int or min(line, column) < 1
            or not isinstance(target, str) or not target or level not in LEVELS
            or (mode is not None and mode not in MODES)):
        raise ValueError("invalid primary position, level, target or mode")
    return Site(name, path, line, column), target, mode, level


def source_range(path, line, column, end_line, end_column):
    if (any(type(value) is not int or value < 1 for value in (line, column, end_line, end_column))
            or (end_line, end_column) < (line, column)):
        raise ValueError("invalid primary span range")
    return path, line, column, end_line, end_column


def edit_count(message):
    spans = message["spans"]
    children = message.get("children", [])
    if not isinstance(spans, list) or not isinstance(children, list):
        raise ValueError("invalid Cargo message collection")
    count = 0
    for span in spans:
        if type(span["is_primary"]) is not bool:
            raise ValueError("invalid primary flag")
        if (replacement := span.get("suggested_replacement")) is not None:
            if not isinstance(replacement, str):
                raise ValueError("invalid suggested replacement")
            count += 1
    return count + sum(edit_count(child) for child in children)


def compiler_message(record, evidence, root):
    message = record["message"]
    level = message["level"]
    if level not in LEVELS:
        if level in ("note", "help", "failure-note"):
            return
        raise ValueError("unexpected Cargo diagnostic level")
    code = message["code"]
    name = "uncoded" if code is None else identifier(code["code"])
    if edits := edit_count(message):
        evidence.edits[name] += edits
    spans = [s for s in message["spans"] if s["is_primary"]]
    if len(spans) > 1:
        evidence.multi[name] += 1
    if code is None or not spans or (path := relative(spans[0]["file_name"], root)) is None:
        evidence.unlocated[name] += 1
        return
    profile = record.get("profile")
    mode = None
    if profile is not None:
        if type(profile["test"]) is not bool:
            raise ValueError("invalid Cargo test profile")
        mode = "test" if profile["test"] else "normal"
    first = spans[0]
    position = anchor(name, path, first["line_start"], first["column_start"],
                      record["target"]["name"], mode, level)
    evidence.sites[position] += 1
    if len(spans) > 1:
        sequence = tuple(source_range(relative(span["file_name"], root), span["line_start"],
                                      span["column_start"], span["line_end"], span["column_end"])
                         for span in spans)
        if all(part[0] is not None for part in sequence):
            evidence.primary_sequences[position, sequence] += 1
    for group in cargo_groups(message, lambda path: relative(path, root)):
        evidence.groups[position, group] += 1


def cargo_evidence(lines, root):
    evidence = Evidence()
    success = None
    for number, line in enumerate(lines, 1):
        if success is not None:
            raise ValueError("data after Cargo build-finished")
        try:
            record = json.loads(line)
            reason = record["reason"]
            if reason == "compiler-message":
                compiler_message(record, evidence, root)
            elif reason == "build-finished":
                success = record["success"]
                if type(success) is not bool:
                    raise ValueError("invalid Cargo status")
            elif reason not in ("compiler-artifact", "build-script-executed"):
                raise ValueError("unknown Cargo record")
        except (ValueError, KeyError, TypeError, AttributeError) as error:
            raise ValueError(f"invalid Cargo record on line {number}") from error
    if success is None:
        raise ValueError("missing Cargo build-finished")
    return success, evidence


def scan_evidence(report, root):
    evidence = Evidence()
    registry = {identifier(r["name"]): r["status"] for r in report["coverage"]}
    if (not registry or len(registry) != len(report["coverage"])
            or not set(registry.values()) <= {"exact", "partial", "unsupported"}):
        raise ValueError("invalid Whippy registry")
    outcome = report["outcome"]
    if (outcome not in ("clean", "incomplete", "findings", "failed")
            or not isinstance(report["diagnostics"], (tuple, list))
            or bool(report["diagnostics"]) != (outcome in ("findings", "failed"))):
        raise ValueError("invalid Whippy outcome")
    for row in report["diagnostics"]:
        name = identifier(row["code"])
        if name not in registry and name != "E0063":
            if "severity" in row or name.startswith("clippy::"):
                raise ValueError("unregistered Whippy finding")
            evidence.issues[name] += 1
            continue
        if outcome == "failed":
            raise ValueError("setup failure contains a lint")
        path = relative(row["path"], root)
        if path is None or row["mode"] not in MODES:
            raise ValueError("unusable Whippy source or mode")
        if name == "E0063" and row.get("severity", "error") != "error":
            raise ValueError("invalid error severity")
        level = "error" if name == "E0063" else row["severity"]
        position = anchor(name, path, row["line"], row["column"], row["target"], row["mode"], level)
        evidence.sites[position] += 1
        spans = row.get("primary_spans", [])
        if not isinstance(spans, list):
            raise ValueError("invalid primary span sequence")
        if spans:
            sequence = tuple(source_range(relative(span["path"], root), span["line"], span["column"],
                                          span["end_line"], span["end_column"]) for span in spans)
            if (len(sequence) < 2 or sequence[0][:3] != (path, row["line"], row["column"])
                    or any(part[0] is None for part in sequence)):
                raise ValueError("primary span sequence does not agree with its anchor")
            evidence.primary_sequences[position, sequence] += 1
        for group in scan_groups(row, lambda path: relative(path, root)):
            evidence.groups[position, group] += 1
    raw_gaps = report.get("configuration_gaps", []) if outcome == "failed" else report["configuration_gaps"]
    if not isinstance(raw_gaps, list):
        raise ValueError("invalid configuration gaps")
    gaps = Counter(identifier(gap["kind"]) for gap in raw_gaps)
    if outcome == "clean" and (gaps or set(registry.values()) != {"exact"}):
        raise ValueError("clean report with incomplete coverage")
    return registry, gaps, evidence
