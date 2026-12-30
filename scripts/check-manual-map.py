"""Check the written Option map replacements against pinned stderr and fixed source."""
from collections import Counter
import json
from pathlib import Path
import re
import sys

from clippy_tree import CACHE
from nagz_differential import require
from project_edits import scan_groups

FIXTURE = "ui/manual_map_option.rs"
LINT = "clippy::manual_map"
TARGETS = {12, 24, 32, 49, 55, 61, 67, 73, 87, 94, 100, 106, 112, 118, 210, 219}


def verify(report, path=FIXTURE, targets=TARGETS):
    fixture = CACHE / path
    lines = fixture.read_text().splitlines()
    fixed = fixture.with_suffix(".fixed").read_text().splitlines()
    stderr = fixture.with_suffix(".stderr").read_text()
    references = re.findall(
        rf"^error: (manual implementation of `Option::map`)\n +--> tests/{re.escape(path)}:(\d+):(\d+)(?:(?!^error:)[\s\S])*?help: try: `([^`]+)`",
        stderr, re.M)
    expected = {}
    for message, line, column, replacement in references:
        start = (int(line), int(column))
        if start[0] not in targets:
            continue
        end = next(i for i in range(start[0], len(lines)) if lines[i].endswith("};"))
        if lines[start[0] - 1][:start[1] - 1] + replacement + ";" not in fixed:
            raise ValueError(("fixed source", start, replacement))
        expected[start] = (message, (end + 1, len(lines[end])), replacement)
    require("pinned sites", targets, {line for line, _ in expected})
    if any(r["code"] == LINT and r["path"] == FIXTURE and r["line"] == 80
           for r in report["diagnostics"]):
        raise ValueError("unit mapping with option_map_unit_fn enabled")
    rows = [r for r in report["diagnostics"] if r["code"] == LINT and r["path"] == path
            and r["line"] in targets]
    require("primary spans", Counter(expected.keys()), Counter((r["line"], r["column"]) for r in rows))
    for row in rows:
        start = row["line"], row["column"]
        message, end, replacement = expected[start]
        if row["message"] != message or row["severity"] != "warning":
            raise ValueError(row)
        group, = scan_groups(row, lambda path: path)
        if tuple(group) != ((path, start, end, replacement, "MachineApplicable"),):
            raise ValueError((group, expected[start]))


if __name__ == "__main__":
    report = json.loads(Path(sys.argv[1]).read_bytes())
    verify(report)
    verify(report, "ui/manual_map_option_2.rs", {65, 71, 76})
