"""Verify Option dereference fixes from a retained selected UI report."""
from collections import Counter
import json
from pathlib import Path
import re
import sys

from clippy_tree import CACHE
from nagz_differential import require
from project_edits import scan_groups

FIXTURE = "ui/option_as_ref_deref.rs"
LINT = "clippy::option_as_ref_deref"


def offset(lines, point):
    line, column = point
    if not 1 <= line <= len(lines) or not 1 <= column <= len(lines[line - 1].rstrip("\r\n")) + 1:
        raise ValueError(point)
    return sum(map(len, lines[:line - 1])) + column - 1


def verify(report):
    fixture = CACHE / FIXTURE
    source = fixture.read_text()
    lines = source.splitlines(keepends=True)
    stderr = fixture.with_suffix(".stderr").read_text()
    references = re.findall(
        r"^error: (called .+ on an `Option` value)\n +--> tests/ui/option_as_ref_deref\.rs:(\d+):(\d+)",
        stderr, re.M)
    expected = Counter((int(line), int(column), message) for message, line, column in references)
    if len(expected) != 18 or expected.total() != 18:
        raise ValueError("unexpected pinned Option dereference reference count")
    rows = [r for r in report["diagnostics"] if r["code"] == LINT and r["path"] == FIXTURE]
    require("primary diagnostics", expected, Counter((r["line"], r["column"], r["message"]) for r in rows))
    hints = re.findall(r"help: consider using as_deref(?:_mut)?: `([^`]+)`", stderr)
    replacements = {(int(line), int(column)): hint
                    for (_, line, column), hint in zip(references, hints, strict=True)}
    if len(replacements) != len(references):
        raise ValueError("ambiguous pinned replacement locations")
    edits = []
    for row in rows:
        ((path, start, end, replacement, applicability),), = scan_groups(row, lambda path: path)
        if (path != FIXTURE or start != (row["line"], row["column"])
                or applicability != "MachineApplicable" or row["severity"] != "warning"):
            raise ValueError(row)
        if replacement != replacements[start]:
            raise ValueError(("unexpected replacement", start, replacement))
        edits.append((offset(lines, start), offset(lines, end), replacement))
    limit = len(source)
    for start, end, replacement in sorted(edits, reverse=True):
        if not start < end <= limit:
            raise ValueError("empty or overlapping edit")
        source = source[:start] + replacement + source[end:]
        limit = start
    if source != fixture.with_suffix(".fixed").read_text():
        raise ValueError("applied edits differ from the pinned fixed source")


if __name__ == "__main__":
    verify(json.loads(Path(sys.argv[1]).read_bytes()))
