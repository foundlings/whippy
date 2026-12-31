"""Compare manual_inspect identity-map controls with Clippy and served edits."""
from collections import Counter
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::manual_inspect"
SOURCE = Path("corpus/typed/manual_inspect_map.rs")
POSITIVE_COUNT = 13
QUIET_COUNT = 11
PINNED_STARTS = (
    (5, 21), (11, 21), (17, 21), (23, 21), (31, 21), (83, 41),
    (110, 33), (122, 21), (138, 46), (155, 34), (161, 35), (169, 10), (202, 30),
)


def marked(text, marker):
    return {
        line_number: line.partition("//")[2].strip()
        for line_number, line in enumerate(text.splitlines(), 1)
        if line.partition("//")[2].strip() == marker
    }


def method_starts(text, lines, path, level):
    result = Counter()
    source = text.splitlines()
    for line_number in lines:
        line = source[line_number - 1]
        code = line.partition("//")[0]
        name = "map_err" if ".map_err" in code else "map"
        column = code.rindex(f".{name}") + 2
        result[Finding(LINT, path, line_number, column, level)] += 1
    return result


def reference(directory, text, level, positives=POSITIVE_COUNT, quiet=QUIET_COUNT):
    raw = driver(directory, text, {LINT})
    hits = marked(text, "hit")
    quiet_sites = marked(text, "quiet")
    require("positive marker count", positives, len(hits))
    require("quiet marker count", quiet, len(quiet_sites))
    require("exact pinned driver starts", method_starts(text, hits, "main.rs", level), locations(raw))
    return raw


def with_level(text, level):
    return text.replace(
        "#![allow(dead_code)]",
        f"#![allow(dead_code)]\n#![{level}(clippy::manual_inspect)]",
        1,
    )


def verify_baseline():
    records = [
        json.loads(line)
        for line in Path("corpus/clippy/references.jsonl").read_text().splitlines()
    ]
    rows = [record for record in records if record.get("output") == "ui/manual_inspect.stderr"]
    if len(rows) != 1:
        raise ValueError(("manual_inspect baseline record", len(rows)))
    record = rows[0]
    sites = record.get("sources", {}).get("ui/manual_inspect.rs", [])
    starts = tuple((line, column) for name, line, column in sites if name == LINT)
    require("pinned manual_inspect baseline errors", len(PINNED_STARTS), record.get("errors"))
    require("pinned manual_inspect starts", PINNED_STARTS, starts)


def main():
    verify_baseline()
    source = SOURCE.read_text()
    repaired = source.replace(
        "Some(0).map(|value| { if value == 0 { panic!(); } value }); // hit",
        "Some(0).map(|value| { if value == 0 { panic!(); } value + 1 }); // quiet",
        1,
    )
    if repaired == source:
        raise ValueError("missing served nonidentity repair")
    require("edited positive marker count", POSITIVE_COUNT - 1, len(marked(repaired, "hit")))
    require("edited quiet marker count", QUIET_COUNT + 1, len(marked(repaired, "quiet")))
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        driver_directory = directory / "driver"
        driver_directory.mkdir()
        for clippy in (False, True):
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
    print("Thirteen pinned manual_inspect starts, quiet controls and served reversal matched.")


if __name__ == "__main__":
    main()
