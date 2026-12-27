"""Compare primary lint locations, preserving multiplicity across targets."""
import re
import os
from collections import Counter, defaultdict
import json
from dataclasses import dataclass
from pathlib import Path

LOG_DIGEST = "0aacf10bbbaa974a0aa9a7b6aae6fae007411af15d9708cfda4a6a89ab092dbb"
LOG = Path("corpus/control/diagnostics.txt")
UI_BASELINE = Path("corpus/control/ui-matches.json")


@dataclass(frozen=True, order=True)
class Site:
    lint: str
    path: str
    line: int
    column: int


@dataclass
class Evidence:
    findings: list[Site]
    compiler: Counter
    summaries: int


def classify(message, block):
    link = re.search(r"rust-clippy/[^/]+/index\.html#([a-z_0-9]+)", block)
    if link:
        return "clippy::" + link[1]
    level = re.search(r"`-D ((?:clippy::)?[a-z0-9_-]+)` implied by `-D warnings`", block)
    if level:
        return level[1].replace("-", "_")
    if re.fullmatch(r"(?:function|constant|type alias) `[^`]+` is never used", message):
        return "dead_code"
    if message == "this lint expectation is unfulfilled":
        return "unfulfilled_lint_expectations"
    raise ValueError(f"unclassified gate error: {message}")


def parse(text):
    evidence = Evidence([], Counter(), 0)
    for item in re.split(r"(?=^error)", text, flags=re.MULTILINE):
        if not item.startswith("error"):
            continue
        header, _, body = item.partition("\n")
        if re.fullmatch(r"error: could not compile `[^`]+` .+ due to \d+ previous errors?", header):
            evidence.summaries += 1
            continue
        code = re.match(r"error\[(E\d{4})\]: ", header)
        if code:
            evidence.compiler[code[1]] += 1
            continue
        block = body.partition("\n\n")[0]
        span = re.match(r"\s*--> (.+):(\d+):(\d+)$", block, re.MULTILINE)
        if not span or not header.startswith("error: "):
            raise ValueError(f"missing primary location: {header}")
        lint = classify(header.removeprefix("error: "), block)
        evidence.findings.append(Site(lint, os.path.normpath(span[1]), int(span[2]), int(span[3])))
    return evidence


def compare(expected, actual, names):
    left, right = Counter(expected), Counter(actual)
    groups = {"found": left & right, "missed": left - right, "false": right - left}
    lints = set(names) | {site.lint for site in left | right}
    return {
        lint: {kind: sum(count for site, count in sites.items() if site.lint == lint)
               for kind, sites in groups.items()}
        for lint in sorted(lints)
    }


def observations(report):
    if report["outcome"] not in {"clean", "incomplete", "findings"}:
        raise ValueError(f"failed scan: {report['diagnostics'][:1]}")
    names = {row["name"] for row in report["coverage"]}
    if not names:
        raise ValueError("missing lint registry")
    actual = []
    for diagnostic in report["diagnostics"]:
        lint = diagnostic["code"]
        if lint not in names:
            raise ValueError(f"non-lint diagnostic: {diagnostic}")
        path = diagnostic.get("path")
        if isinstance(path, str) and path:
            path = os.path.normpath(path)
        line, column = diagnostic.get("line"), diagnostic.get("column")
        if (not isinstance(path, str) or not path or Path(path).is_absolute()
                or ".." in Path(path).parts or type(line) is not int or line <= 0
                or type(column) is not int or column <= 0):
            raise ValueError(f"incomplete primary span: {diagnostic}")
        actual.append(Site(lint, path, line, column))
    return actual


def pinned():
    from hashlib import sha256
    raw = LOG.read_bytes()
    if sha256(raw).hexdigest() != LOG_DIGEST:
        raise ValueError("changed control diagnostics")
    return parse(raw.decode())


def read_ui_baseline():
    """Read lint and path groups of line, column and multiplicity triples."""
    retained = Counter()
    for lint, path, positions in json.loads(UI_BASELINE.read_text(encoding="utf-8")):
        if not isinstance(lint, str) or not isinstance(path, str):
            raise ValueError(f"invalid UI baseline lint or path: {lint!r}, {path!r}")
        for line, column, count in positions:
            site = Site(lint, path, line, column)
            if site in retained or any(type(value) is not int or value <= 0
                                       for value in (line, column, count)):
                raise ValueError(f"invalid or repeated UI baseline entry: {site}, {count}")
            retained[site] = count
    return retained


def write_ui_baseline(destination, matched):
    groups = defaultdict(list)
    for site, count in sorted(matched.items()):
        groups[site.lint, site.path].append((site.line, site.column, count))
    rows = ",\n".join(
        "  " + json.dumps((lint, path, positions), separators=(",", ":"))
        for (lint, path), positions in groups.items()
    )
    with destination.open("x", encoding="utf-8") as file:
        file.write(f"[\n{rows}\n]\n")


def require_ui_score(left, right):
    """Apply to the pinned Clippy population after filtering by registered names."""
    if extra := right - left:
        raise ValueError(f"extra primary sites: {extra}")
    found = (left & right).total()
    if found < 181:
        raise ValueError(f"only matched {found} pinned sites")

    retained = read_ui_baseline()
    if not retained:
        raise ValueError("empty UI baseline")
    if missing := retained - left:
        raise ValueError(f"baseline sites missing from pinned Clippy UI: {missing}")
    if lost := retained - right:
        raise ValueError(f"lost previously matched primary sites: {lost}")
