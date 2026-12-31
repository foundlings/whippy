"""Strict observations of diagnostics from independent executables."""
from collections import Counter
import json
import re
from typing import NamedTuple

from nagz_inventory import check_binary


class Finding(NamedTuple):
    lint: str
    path: str
    line: int
    column: int
    level: str


DIAGNOSTIC = re.compile(
    r"(warning|error): [^\n]+\n  --> (.+?):([1-9]\d*):([1-9]\d*)\n"
    r"  = note: `((?:clippy::)?[a-z0-9_]+)`\n\n"
)
SUMMARY = re.compile(
    r"files=(\d+) cache_hits=0 findings=(\d+) threads=1 cache_load_ms=\d+ total_ms=\d+\n"
)


def parse_nagz(code, output, summary, *, files=1):
    """Require all output to come from the specified uncached inputs."""
    totals = SUMMARY.fullmatch(summary)
    if totals is None or int(totals[1]) != files:
        raise ValueError(f"unexpected nagz summary {summary[:180]!r}")
    findings = Counter()
    at = 0
    while at < len(output):
        diagnostic = DIAGNOSTIC.match(output, at)
        if diagnostic is None:
            raise ValueError(f"unparsed nagz output {output[at:at+180]!r}")
        level, path, line, column, lint = diagnostic.groups()
        findings[Finding(lint, path, int(line), int(column), level)] += 1
        at = diagnostic.end()
    if findings.total() != int(totals[2]) or code != int(any(f.level == "error" for f in findings)):
        raise ValueError(("nagz status or count", code, totals[2], findings))
    return findings


def require_whippy_status(code, report, *, profile=False):
    if not isinstance(report, dict) or not isinstance(report.get("diagnostics"), list):
        raise ValueError("missing Whippy diagnostics")
    outcome = report.get("outcome")
    statuses = {"clean": 0, "findings": 1, "incomplete": 3}
    if profile:
        has_error = any(d.get("severity") != "warning" for d in report["diagnostics"])
        statuses.update(findings=int(has_error), incomplete=0)
    if outcome not in statuses or statuses[outcome] != code:
        raise ValueError(("Whippy status", code, outcome))
    if bool(report["diagnostics"]) != (outcome == "findings"):
        raise ValueError("inconsistent Whippy findings")


def parse_whippy(code, output, *, profile=False):
    report = json.loads(output)
    require_whippy_status(code, report, profile=profile)
    return Counter(Finding(d["code"], d["path"], d["line"], d["column"], d["severity"])
                   for d in report["diagnostics"])


def require(label, expected, observed):
    if observed != expected:
        raise ValueError({"case": label, "missing": expected - observed,
                          "extra": observed - expected})
