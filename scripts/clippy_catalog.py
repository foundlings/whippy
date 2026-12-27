"""Join the pinned driver's lint and group tables to Whippy's generated registry."""
import argparse
from collections import Counter
from pathlib import Path
import re
import subprocess

VERSION = "clippy 0.1.100 (0ef1bc3860 2026-11-09)"
CHECKS = "Lint checks loaded by this crate:"
GROUPS = "Lint groups loaded by this crate:"
NAME = r"clippy::[a-z0-9]+(?:-[a-z0-9]+)*"
OUTPUT = Path("docs/clippy-catalog.md")


def registry(markdown):
    rows = {}
    for line in markdown.splitlines():
        if not line.startswith("| `"):
            continue
        match = re.fullmatch(r"\| `([a-z0-9_:]+)` \| (unsupported|partial|exact) \| .*", line)
        if not match or match[1] in rows:
            raise ValueError(f"invalid or duplicate registry entry {line}")
        rows[match[1]] = match[2]
    if not {"clippy::unwrap_used", "unused_variables"} <= rows.keys():
        raise ValueError("missing coverage controls")
    return rows


def table(text, heading, end, columns):
    if text.count(heading) != 1:
        raise ValueError(f"expected one {heading}")
    body = text.split(heading)[1]
    if end:
        body = body.split(end)[0]
    lines = [line.strip() for line in body.splitlines() if line.strip()]
    if len(lines) < 3 or lines[0].split() != columns or set(lines[1]) - {" ", "-"}:
        raise ValueError(f"unexpected header in {heading}")
    return lines[2:]


def driver(text):
    levels = {}
    for line in table(text, CHECKS, GROUPS, ["name", "default", "meaning"]):
        row = re.fullmatch(rf"({NAME})\s+(allow|warn|deny)\s+.+", line)
        if not row or row[1] in levels:
            raise ValueError(f"invalid or duplicate Clippy lint {line}")
        levels[row[1]] = row[2]
    if Counter(levels.values()) != {"allow": 337, "warn": 428, "deny": 67}:
        raise ValueError("pinned driver default counts changed")
    groups = set()
    memberships = {name: set() for name in levels}
    for line in table(text, GROUPS, None, ["name", "sub-lints"]):
        group, members = line.split(None, 1)
        if not re.fullmatch(NAME, group) or group in levels or group in groups:
            raise ValueError(f"invalid or duplicate group {group}")
        groups.add(group)
        for name in members.split(", "):
            if name not in levels or group in memberships[name]:
                raise ValueError(f"unknown or duplicate {group} member {name}")
            memberships[name].add(group)
    if len(groups) != 10 or not all(memberships.values()):
        raise ValueError("incomplete group table")
    if "clippy::restriction" not in memberships.get("clippy::unwrap-used", set()):
        raise ValueError("missing unwrap_used group control")
    return levels, memberships


def catalog(version, text, coverage):
    if version != VERSION:
        raise ValueError(f"expected {VERSION}, got {version}")
    levels, groups = driver(text)
    rustc = {row.split()[0].replace("-", "_") for row in table(
        text, "Lint checks provided by rustc:", "Lint groups provided by rustc:",
        ["name", "default", "meaning"])}
    names = {name.replace("-", "_") for name in levels}
    if unknown := coverage.keys() - names - rustc:
        raise ValueError(f"registry names absent from pinned driver {sorted(unknown)}")
    counts = Counter(coverage.get(name, "untracked") for name in names)
    lines = [
        "# Clippy catalog", "",
        f"Generated with `python3 scripts/clippy_catalog.py` from `{version}`.", "",
        f"Of {len(names)} driver lints, {counts['exact']} are exact, {counts['partial']} partial, "
        f"{counts['unsupported']} unsupported and {counts['untracked']} untracked.", "",
        "Untracked means absent from the [coverage registry](lint-status.md). "
        "The driver reports the defaults and groups. Whippy support is a separate column. "
        "Rustc lints are checked against the compiler list and excluded from these totals.", "",
        "| Lint | Default | Driver groups | Whippy |", "| --- | --- | --- | --- |",
    ]
    for name in sorted(names):
        key = name.replace("_", "-")
        member = ", ".join(sorted(groups[key]))
        lines.append(f"| `{name}` | {levels[key]} | {member} | {coverage.get(name, 'untracked')} |")
    return "\n".join(lines) + "\n"


def check_fresh(expected, stored):
    if expected != stored:
        raise ValueError(f"stale catalog, regenerate with python3 scripts/clippy_catalog.py > {OUTPUT}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    version = subprocess.check_output(["clippy-driver", "-V"], text=True).strip()
    help_text = subprocess.check_output(["clippy-driver", "-W", "help"], text=True)
    result = catalog(version, help_text, registry(Path("docs/lint-status.md").read_text()))
    if args.check:
        check_fresh(result, OUTPUT.read_text())
    else:
        print(result, end="")
