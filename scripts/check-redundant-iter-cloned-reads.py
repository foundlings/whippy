"""Compare read-only callback cloning controls, evidence and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::redundant_iter_cloned"
SOURCE = Path("corpus/typed/redundant_iter_cloned_reads.rs")
POSITIVE_COUNT = 6
QUIET_COUNT = 7


def marked(text, marker, level):
    findings = Counter()
    for line_number, line in enumerate(text.splitlines(), 1):
        if not line.rstrip().endswith(f"// {marker}"):
            continue
        start = line.find("Custom" if "Custom.cloned" in line else "values")
        if start < 0:
            raise ValueError(("marked callback has no iterator expression", line_number, line))
        findings[Finding(LINT, "main.rs", line_number, start + 1, level)] += 1
    return findings


def reference(directory, text, level):
    raw = driver(directory, text, {LINT})
    require("positive marker count", POSITIVE_COUNT, sum(marked(text, "hit", level).values()))
    require("quiet control count", QUIET_COUNT, len(marked(text, "quiet", level)))
    require("exact original driver starts", marked(text, "hit", level), locations(raw))
    return raw


def at_level(text, level):
    return text.replace(
        "#![warn(clippy::redundant_iter_cloned)]",
        f"#![{level}(clippy::redundant_iter_cloned)]",
        1,
    )


def unanswered_fact(report, source):
    marker = "input.cloned().map(|item| item.len())"
    start = source.encode().index(marker.encode())
    span = {"start": start, "end": start + len(marker.encode())}
    facts = report.get("evidence", {}).get("main.rs", [])
    matches = [
        fact
        for fact in facts
        if fact.get("ask")
        == {"span": span, "want": {"iterator_check": "redundant_cloned_callback"}}
    ]
    if len(matches) != 1 or matches[0].get("answer") != {"unavailable": "unresolved"}:
        raise ValueError(("exact unresolved callback-clone fact", span, matches))


def main():
    source = SOURCE.read_text()
    edited = source.replace(
        "values.iter().cloned().map(|item| item.len()); // hit",
        "values.iter().map(|item| item.len()); // quiet",
        1,
    )
    if edited == source:
        raise ValueError("missing served clone-removal edit")
    require("edited quiet marker count", QUIET_COUNT + 1, len(marked(edited, "quiet", "warning")))
    unresolved = (
        "#![allow(dead_code)]\n#![warn(clippy::redundant_iter_cloned)]\n"
        "fn unresolved<T>(input: T) { let _ = input.cloned().map(|item| item.len()); }\nfn main() {}"
    )
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        driver_directory = directory / "driver"
        driver_directory.mkdir()
        for clippy in (False, True):
            for level in ("warn", "deny"):
                original = at_level(source, level)
                repaired = at_level(edited, level)
                severity = "warning" if level == "warn" else "error"
                expected = reference(driver_directory, original, severity)
                quiet = driver(driver_directory, repaired, {LINT})
                require("five retained driver starts", marked(repaired, "hit", severity), locations(quiet))
                before = check(root, original, {LINT}, expected, clippy=clippy)
                after = check(root, repaired, {LINT}, quiet, clippy=clippy)
                compare_served(
                    BINARY,
                    root,
                    directory / f"cache-{clippy}-{level}",
                    root / "main.rs",
                    [(original, before), (repaired, after), (original, before)],
                    clippy=clippy,
                )
            report = check(root, unresolved, {LINT}, Counter(), clippy=clippy,
                           options=("--evidence",))
            unanswered_fact(report, unresolved)
    print("Six original callback starts, quiet controls, exact unresolved evidence and reversals matched.")


if __name__ == "__main__":
    main()
