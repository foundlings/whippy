"""Compare original Option slice controls with Rust 1.100 Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::manual_option_as_slice"
NAMES = {LINT}
SOURCE_PATH = Path("corpus/typed/option_as_slice.rs")
POSITIVE_ANCHORS = (
    ("match-branches", "match value.as_ref()"),
    ("if-let-branches", "if let Some(item) = value.as_ref()"),
    ("map-or-explicit", "value.as_ref().map_or(&[][..], std::slice::from_ref)"),
    ("map-or-else-default", "value.as_ref().map_or_else(Default::default, std::slice::from_ref)"),
    ("map-default", "value.as_ref().map(std::slice::from_ref).unwrap_or_default()"),
    ("map-or-else-empty-range", "value\n        .as_ref()\n        .map_or_else(|| &[9][..0], std::slice::from_ref)"),
    ("aliased-from-ref", "value\n            .as_ref()\n            .map_or_else(<&[_]>::default, one_ref)"),
)
REPAIR_ANCHOR = POSITIVE_ANCHORS[2][1]


def starts(source, level="warning", anchors=POSITIVE_ANCHORS):
    expected = Counter()
    for marker, expression in anchors:
        marker_offset = source.index(f"control: {marker}")
        offset = source.rfind(expression, 0, marker_offset)
        if offset < 0:
            raise ValueError(("missing marked Option slice expression", marker))
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        expected[Finding(LINT, "main.rs", line, column, level)] += 1
    return expected


def unavailable_from_ref(report, source):
    encoded = source.encode()
    start = encoded.index(b"from_ref")
    ask = {
        "span": {"start": start, "end": start + len(b"from_ref")},
        "want": {"standard_item": "slice_from_ref"},
    }
    facts = report.get("evidence", {}).get("main.rs", [])
    matches = [fact for fact in facts if fact.get("ask") == ask]
    if len(matches) != 1 or matches[0].get("answer") != {"unavailable": "unresolved"}:
        raise ValueError(("expected exact unavailable from_ref identity", ask, matches))


def denied(source):
    return source.replace(
        "#![warn(clippy::manual_option_as_slice)]",
        "#![deny(clippy::manual_option_as_slice)]",
        1,
    )


def main():
    source = SOURCE_PATH.read_text()
    repaired = source.replace(REPAIR_ANCHOR, "value.as_slice()", 1)
    if repaired == source:
        raise ValueError("Option slice repair did not change the selected site")
    expected = starts(source)
    repaired_expected = expected - starts(source, anchors=(POSITIVE_ANCHORS[2],))
    denied_source = denied(source)
    denied_expected = starts(denied_source, "error")
    unresolved = """fn unresolved(value: Option<u8>) {
    let _ = value.as_ref().map_or_else(|| &[][..], from_ref);
}
fn main() {}
"""

    with tempfile.TemporaryDirectory(prefix="manual-option-as-slice.", dir="scratch") as name:
        folder = Path(name).resolve()
        project = package(folder)
        pinned = driver(folder, source, NAMES)
        require("original positive and quiet control starts", expected, locations(pinned))
        pinned_denied = driver(folder, denied_source, NAMES)
        require("deny changes severity only", denied_expected, locations(pinned_denied))
        pinned_repaired = driver(folder, repaired, NAMES)
        require(
            "repair removes exactly one original positive",
            repaired_expected,
            locations(pinned_repaired),
        )

        denied_repaired = denied(repaired)
        pinned_denied_repaired = driver(folder, denied_repaired, NAMES)
        require(
            "deny repair removes exactly one original positive",
            denied_expected - starts(denied_source, "error", (POSITIVE_ANCHORS[2],)),
            locations(pinned_denied_repaired),
        )

        for clippy in (False, True):
            clean = check(project, source, NAMES, pinned, clippy=clippy, messages=True)
            denied_clean = check(project, denied_source, NAMES, pinned_denied, clippy=clippy, messages=True)
            changed = check(project, repaired, NAMES, pinned_repaired, clippy=clippy, messages=True)
            edits(project, (source, clean), (repaired, changed), (source, clean), clippy=clippy)
            denied_changed = check(
                project, denied_repaired, NAMES, pinned_denied_repaired, clippy=clippy, messages=True
            )
            edits(project, (denied_source, denied_clean), (denied_repaired, denied_changed),
                  (denied_source, denied_clean), clippy=clippy)
            unresolved_report = check(
                project,
                unresolved,
                NAMES,
                Counter(),
                clippy=clippy,
                options=("--evidence",),
            )
            unavailable_from_ref(unresolved_report, unresolved)

    print("Seven original positive starts and all quiet controls matched.")
    print("The unresolved from_ref identity is checked at its exact ask span.")


if __name__ == "__main__":
    main()
