"""Compare original map identity struct controls, evidence and served edits."""
from collections import Counter
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::map_identity"
SOURCE = Path("corpus/typed/map_identity_structs.rs").read_text()
UNRESOLVED = """#![warn(clippy::map_identity)]
#![allow(dead_code)]
fn unresolved(input: impl Iterator<Item = Missing>) {
    let _ = input.map(|Missing { field }| Missing { field }).collect::<Vec<_>>();
}
fn main() {}
"""
SCRATCH = Path("scratch")


def marked(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "// hit" not in line:
            continue
        start = line.find(".map(")
        if start < 0:
            raise ValueError(("marked line has no map call", number, line))
        findings[Finding(LINT, "main.rs", number, start + 1, level)] += 1
    return findings


def at_level(source, level):
    return source.replace("#![warn(clippy::map_identity)]", f"#![{level}(clippy::map_identity)]", 1)


def unresolved_control(root, clippy):
    report = check(root, UNRESOLVED, {LINT}, Counter(), clippy=clippy, options=("--evidence",))
    facts = report["evidence"]["main.rs"]
    observed = [
        fact for fact in facts
        if fact["ask"]["want"] == {"iterator_map": "map_identity"}
        and fact["answer"] == {"unavailable": "unresolved"}
    ]
    if len(observed) != 1:
        raise ValueError(("exact unresolved identity fact", observed))
    span = observed[0]["ask"]["span"]
    if ".map(" not in UNRESOLVED[span["start"]:span["end"]]:
        raise ValueError(("unresolved fact has wrong source span", observed[0]))


def main():
    SCRATCH.mkdir(exist_ok=True)
    require("explicit original marker count", 6, sum(marked(SOURCE, "warning").values()))
    edited = SOURCE.replace(
        "Record { first, second }).collect(); // hit",
        "Record { first: second, second: first }).collect(); // hit",
        1,
    ).replace(" // hit", "", 1)
    require("explicit swapped-site marker count", 5, sum(marked(edited, "warning").values()))

    with TemporaryDirectory(dir=SCRATCH) as temporary:
        folder = Path(temporary).resolve()
        driver_folder = folder / "driver"
        driver_folder.mkdir()
        root = package(folder)
        for clippy in (False, True):
            for level in ("warn", "deny"):
                before = at_level(SOURCE, level)
                after = at_level(edited, level)
                severity = "warning" if level == "warn" else "error"
                pinned = driver(driver_folder, before, {LINT})
                repaired = driver(driver_folder, after, {LINT})
                require(f"pinned {level} original starts", marked(before, severity), locations(pinned))
                require(f"pinned {level} swapped starts", marked(after, severity), locations(repaired))
                original_report = check(root, before, {LINT}, pinned, clippy=clippy)
                edited_report = check(root, after, {LINT}, repaired, clippy=clippy)
                edits(
                    root,
                    (before, original_report),
                    (after, edited_report),
                    (before, original_report),
                    clippy=clippy,
                )
            unresolved_control(root, clippy)
    print("Six original struct identity starts, unresolved evidence and served reversal matched.")


if __name__ == "__main__":
    main()
