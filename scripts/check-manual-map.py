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
TARGETS = {12, 24, 32, 49, 55, 61, 67, 73, 87, 94, 100, 106, 112, 118, 177, 210, 219}


def verify(report, path=FIXTURE, targets=TARGETS):
    fixture = CACHE / path
    lines = fixture.read_text().splitlines()
    fixed = fixture.with_suffix(".fixed").read_text().splitlines()
    stderr = fixture.with_suffix(".stderr").read_text()
    expected = {}
    for section in re.split(r"(?=^error: )", stderr, flags=re.M):
        primary = re.match(
            rf"error: (manual implementation of `Option::map`)\n +--> tests/{re.escape(path)}:(\d+):(\d+)",
            section)
        if not primary:
            continue
        message, line, column = primary.groups()
        start = (int(line), int(column))
        if start[0] not in targets:
            continue
        end = next(i for i in range(start[0], len(lines)) if lines[i].endswith("};"))
        prefix = lines[start[0] - 1][:start[1] - 1]
        hint = re.search(r"help: try: `([^`]+)`", section)
        if hint:
            replacement = hint[1]
        else:
            changed = "\n".join(re.findall(r"^LL [~+] (.*)$", section, re.M))
            if not changed.startswith(prefix) or not changed.endswith(";"):
                raise ValueError(("multiline replacement", start, changed))
            replacement = changed[len(prefix):-1]
        if "\n" + prefix + replacement + ";\n" not in "\n".join(fixed):
            raise ValueError(("fixed source", start, replacement))
        if start in expected:
            raise ValueError(("duplicate reference", start))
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
    verify(report, "ui/manual_map_option_2.rs", {6, 49, 65, 71, 76, 113})
