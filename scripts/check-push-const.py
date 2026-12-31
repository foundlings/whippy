"""Compare repeated Vec push constants with pinned Clippy and served scans."""
from collections import Counter
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::same_item_push"
SOURCE = Path("corpus/typed/same_item_push_values.rs")
PINNED = ((23, 9), (30, 9), (36, 9), (42, 9), (49, 9), (58, 13))


def marked_lines(text, marker):
    return [
        (number, line.partition("//")[0])
        for number, line in enumerate(text.splitlines(), 1)
        if line.partition("//")[2].strip() == marker
    ]


def expected_sites(text, level):
    sites = Counter()
    for number, code in marked_lines(text, "hit"):
        start = code.index("values.push") + 1
        sites[Finding(LINT, "main.rs", number, start, level)] += 1
    return sites


def reference(directory, text, level, positives=6, quiet=5):
    expected = expected_sites(text, level)
    require("positive marker count", positives, len(marked_lines(text, "hit")))
    require("quiet marker count", quiet, len(marked_lines(text, "quiet")))
    raw = driver(directory, text, {LINT})
    require("independent pushed Vec receiver starts", expected, locations(raw))
    return raw


def verify_baseline():
    records = [json.loads(line) for line in Path("corpus/clippy/references.jsonl").read_text().splitlines()]
    rows = [record for record in records if record.get("output") == "ui/same_item_push.stderr"]
    if len(rows) != 1:
        raise ValueError(("pinned same_item_push baseline record", len(rows)))
    record = rows[0]
    sites = record.get("sources", {}).get("ui/same_item_push.rs", [])
    starts = tuple((line, column) for name, line, column in sites if name == LINT)
    require("pinned same_item_push count", len(PINNED), record.get("errors"))
    require("pinned same_item_push starts", PINNED, starts)


def main():
    verify_baseline()
    source = SOURCE.read_text()
    repaired = source.replace(
        "values.push(before_loop); // hit",
        "values.push(before_loop + 1); // quiet",
        1,
    )
    if repaired == source:
        raise ValueError("missing served edit target")
    require("edited hit count", 5, len(marked_lines(repaired, "hit")))
    require("edited quiet count", 6, len(marked_lines(repaired, "quiet")))
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        driver_directory = directory / "driver"
        driver_directory.mkdir()
        for clippy in (False, True):
            for level in ("warn", "deny"):
                configured = source.replace(
                    "#![allow(dead_code)]",
                    f"#![allow(dead_code)]\n#![{level}(clippy::same_item_push)]",
                    1,
                )
                edited = repaired.replace(
                    "#![allow(dead_code)]",
                    f"#![allow(dead_code)]\n#![{level}(clippy::same_item_push)]",
                    1,
                )
                severity = "warning" if level == "warn" else "error"
                expected = reference(driver_directory, configured, severity)
                edited_expected = reference(
                    driver_directory,
                    edited,
                    severity,
                    positives=5,
                    quiet=6,
                )
                before = check(root, configured, {LINT}, expected, clippy=clippy)
                after = check(root, edited, {LINT}, edited_expected, clippy=clippy)
                compare_served(
                    BINARY,
                    root,
                    directory / f"cache-{clippy}-{level}",
                    root / "main.rs",
                    [(configured, before), (edited, after), (configured, before)],
                    clippy=clippy,
                )
    print("Six pinned same_item_push starts, negative controls and served reversal matched.")


if __name__ == "__main__":
    main()
