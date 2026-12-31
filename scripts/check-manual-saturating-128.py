"""Compare written 128-bit saturation controls with Rust 1.100 Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::manual_saturating_arithmetic"
NAMES = {LINT}
SOURCE_PATH = Path("corpus/typed/saturating_128.rs")
POSITIVE_ANCHORS = (
    ("positive-u128-max", "unsigned.checked_add(1).unwrap_or("),
    ("positive-i128-max", "signed.checked_add(1).unwrap_or("),
    ("negative-i128-min", "signed.checked_add(-1).unwrap_or("),
    ("subtract-positive-i128-min", "signed.checked_sub(1).unwrap_or("),
    ("subtract-negative-i128-max", "signed.checked_sub(-1).unwrap_or("),
    ("unsigned-sub-default", "small.checked_sub(1).unwrap_or_default()"),
)
REPAIR_ANCHOR = POSITIVE_ANCHORS[0][1]


def marked_starts(source, level="warning", anchors=POSITIVE_ANCHORS):
    findings = Counter()
    for marker, expression in anchors:
        marker_offset = source.index(f"control: {marker}")
        offset = source.rfind(expression, 0, marker_offset)
        if offset < 0:
            raise ValueError(("missing control expression", marker, expression))
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        findings[Finding(LINT, "main.rs", line, column, level)] += 1
    return findings


def ask_for_type(source):
    encoded = source.encode()
    call = encoded.index(b"value.checked_add")
    start = call
    return {
        "span": {"start": start, "end": start + len(b"value")},
        "want": "type",
    }


def require_unanswered_type(report, ask):
    facts = report.get("evidence", {}).get("main.rs", [])
    matches = [fact for fact in facts if fact.get("ask") == ask]
    if len(matches) != 1 or matches[0].get("answer") != {"unavailable": "unknown_type"}:
        raise ValueError(("expected exact unanswered type fact", ask, matches))


def denied(source):
    return source.replace(
        "#![warn(clippy::manual_saturating_arithmetic)]",
        "#![deny(clippy::manual_saturating_arithmetic)]",
        1,
    )


def main():
    source = SOURCE_PATH.read_text()
    repaired = source.replace(
        REPAIR_ANCHOR,
        "unsigned.checked_add(1).unwrap_or(u128::MAX)",
        1,
    )
    if repaired == source:
        raise ValueError("repair did not change the marked positive")
    expected = marked_starts(source)
    expected_repaired = expected - marked_starts(source, anchors=(POSITIVE_ANCHORS[0],))
    denied_source = denied(source)
    denied_expected = marked_starts(denied_source, "error")

    with tempfile.TemporaryDirectory(prefix="saturating-128.", dir="scratch") as name:
        project = package(Path(name).resolve())
        pinned = driver(Path(name).resolve(), source, NAMES)
        require("original marked saturation starts", expected, locations(pinned))
        pinned_denied = driver(Path(name).resolve(), denied_source, NAMES)
        require("deny changes only diagnostic severity", denied_expected, locations(pinned_denied))
        pinned_repaired = driver(Path(name).resolve(), repaired, NAMES)
        require(
            "repair removes exactly one marked saturation start",
            expected_repaired,
            locations(pinned_repaired),
        )

        unresolved = """#![allow(dead_code)]
trait LocalCheckedArithmetic {
    fn checked_add(self, amount: i32) -> Option<Self> where Self: Sized;
}
impl<T> LocalCheckedArithmetic for T {
    fn checked_add(self, _amount: i32) -> Option<Self> { Some(self) }
}
fn unresolved_fallback<T>(value: T) {
    let _ = value.checked_add(1).unwrap_or_default();
}
fn main() {}
"""
        for clippy in (False, True):
            report = check(
                project, unresolved, NAMES, Counter(), clippy=clippy,
                options=("--evidence",),
            )
            require_unanswered_type(report, ask_for_type(unresolved))
            before = check(project, source, NAMES, pinned, clippy=clippy, messages=True)
            check(project, denied_source, NAMES, pinned_denied, clippy=clippy, messages=True)
            after = check(project, repaired, NAMES, pinned_repaired, clippy=clippy, messages=True)
            edits(project, (source, before), (repaired, after), clippy=clippy)

    print("Six original positive sites and the written negative controls are pinned.")
    print("Unresolved generic receiver evidence is checked at the exact type ask span.")


if __name__ == "__main__":
    main()
