"""Compare written standard reference-counted pointer clone controls."""
from collections import Counter
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::clone_on_ref_ptr"
SOURCE = Path("corpus/typed/clone_on_ref_ptr.rs")
POSITIVE_COUNT = 13
QUIET_COUNT = 10
PINNED_STARTS = (
    (9, 5), (11, 5), (13, 5), (15, 5), (30, 33), (48, 14), (61, 23),
    (80, 5), (82, 5), (84, 5), (93, 9), (95, 9), (97, 9),
)


def markers(text, marker):
    found = {}
    for number, line in enumerate(text.splitlines(), 1):
        comment = line.partition("//")[2].strip()
        prefix = f"{marker}: "
        if comment.startswith(prefix):
            found[number] = comment.removeprefix(prefix)
        elif comment == marker:
            found[number] = ""
    return found


def expected_starts(text, marker, level):
    result = Counter()
    for line_number, receiver in markers(text, marker).items():
        line = text.splitlines()[line_number - 1]
        column = line.find(receiver) + 1 if receiver else len(line) - len(line.lstrip()) + 1
        if column < 1:
            raise ValueError(("missing marked receiver", line_number, receiver))
        result[Finding(LINT, "main.rs", line_number, column, level)] += 1
    return result


def reference(directory, text, level, *, positives=POSITIVE_COUNT, quiet=QUIET_COUNT):
    raw = driver(directory, text, {LINT})
    hits = markers(text, "hit")
    quiet_markers = markers(text, "quiet")
    require("positive marker count", positives, len(hits))
    require("quiet control count", quiet, len(quiet_markers))
    require("exact original driver starts", expected_starts(text, "hit", level), locations(raw))
    return raw


def with_level(text, level):
    return text.replace(
        "#![allow(dead_code)]",
        f"#![allow(dead_code)]\n#![{level}(clippy::clone_on_ref_ptr)]",
        1,
    )


def default_source(text):
    return text.replace(
        "#[expect(clippy::clone_on_ref_ptr)]",
        "#[allow(clippy::clone_on_ref_ptr)]",
        1,
    )


def unanswered_fact(report, source):
    marker = "unresolved_pointer.clone()"
    start = source.encode().index(marker.encode())
    span = {"start": start, "end": start + len(marker.encode())}
    facts = report.get("evidence", {}).get("main.rs", [])
    expected = {"span": span, "want": "clone_on_ref_ptr"}
    matches = [fact for fact in facts if fact.get("ask") == expected]
    if len(matches) != 1 or matches[0].get("answer") != {"unavailable": "unresolved"}:
        raise ValueError(("exact unresolved clone receiver fact", span, matches))


def main():
    records = [
        json.loads(line)
        for line in Path("corpus/clippy/references.jsonl").read_text().splitlines()
    ]
    pinned = [record for record in records if record.get("output") == "ui/clone_on_ref_ptr.stderr"]
    if len(pinned) != 1:
        raise ValueError(("one indexed clone_on_ref_ptr record", len(pinned)))
    record = pinned[0]
    starts = record.get("sources", {}).get("ui/clone_on_ref_ptr.rs", [])
    actual_starts = [(line, column) for lint, line, column in starts if lint == LINT]
    require("pinned baseline error count", len(PINNED_STARTS), record.get("errors"))
    require("pinned UI indexed starts", PINNED_STARTS, tuple(actual_starts))
    require("pinned UI state", "indexed", record.get("state"))
    require("pinned UI warning count", 0, record.get("warnings"))
    source = SOURCE.read_text()
    repaired = source.replace(
        "rc.clone(); // hit: rc",
        "Rc::clone(&rc); // quiet",
        1,
    )
    if repaired == source:
        raise ValueError("missing served qualified-clone repair")
    require("edited quiet marker count", QUIET_COUNT + 1, len(markers(repaired, "quiet")))
    default = default_source(source)
    unresolved = (
        "#![allow(dead_code)]\n"
        "#![warn(clippy::clone_on_ref_ptr)]\n"
        "fn unresolved(unresolved_pointer: MissingType) { unresolved_pointer.clone(); }\n"
        "fn main() {}\n"
    )
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        driver_directory = directory / "driver"
        driver_directory.mkdir()
        require("default driver silence", Counter(), driver(driver_directory, default, {LINT}))
        for clippy in (False, True):
            default_report = check(root, default, {LINT}, Counter(), clippy=clippy)
            if any(item.get("code") == LINT for item in default_report["diagnostics"]):
                raise ValueError("opt-in lint reported at its default allow level")
            for level in ("warn", "deny"):
                original = with_level(source, level)
                changed = with_level(repaired, level)
                severity = "warning" if level == "warn" else "error"
                expected = reference(driver_directory, original, severity)
                changed_expected = reference(
                    driver_directory,
                    changed,
                    severity,
                    positives=POSITIVE_COUNT - 1,
                    quiet=QUIET_COUNT + 1,
                )
                before = check(root, original, {LINT}, expected, clippy=clippy)
                after = check(root, changed, {LINT}, changed_expected, clippy=clippy)
                compare_served(
                    BINARY,
                    root,
                    directory / f"cache-{clippy}-{level}",
                    root / "main.rs",
                    [(original, before), (changed, after), (original, before)],
                    clippy=clippy,
                )
            report = check(
                root,
                unresolved,
                {LINT},
                Counter(),
                clippy=clippy,
                options=("--evidence",),
            )
            unanswered_fact(report, unresolved)
    print("Thirteen original starts, default allow, controls, exact unresolved evidence and reversals matched.")


if __name__ == "__main__":
    main()
