"""Compare original reference-counted buffer controls with Clippy and Whippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::rc_buffer"
SOURCE = Path("corpus/typed/rc_buffer.rs").read_text()


def marked(source):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "// lint-error" not in line:
            continue
        start = line.find("Rc<")
        if start < 0:
            start = line.find("Arc<")
        if start < 0:
            start = line.find("std::rc::Rc<")
        if start < 0:
            start = line.find("std::sync::Arc<")
        if start < 0:
            raise ValueError(("missing marked wrapper", number, line))
        findings[Finding(LINT, "main.rs", number, start + 1, "error")] += 1
    return findings


def main():
    original = marked(SOURCE)
    require("explicit original marker count", 18, sum(original.values()))
    edited = SOURCE.replace("bytes: Rc<Vec<u8>>, // lint-error", "bytes: Rc<[u8]>,", 1)
    fixed = marked(edited)
    require("explicit one-site repair count", 17, sum(fixed.values()))

    for level in ("warn", "deny"):
        before = SOURCE.replace("#![deny(clippy::rc_buffer)]", f"#![{level}(clippy::rc_buffer)]", 1)
        after = edited.replace("#![deny(clippy::rc_buffer)]", f"#![{level}(clippy::rc_buffer)]", 1)
        with TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            root = package(folder / "project")
            expected_driver = driver(driver_folder, before, {LINT})
            edited_driver = driver(driver_folder, after, {LINT})
            actual_sites = Counter(
                (item.line, item.column)
                for item, count in locations(expected_driver).items()
                for _ in range(count)
            )
            wanted_sites = Counter(
                (item.line, item.column) for item, count in original.items() for _ in range(count)
            )
            require(f"pinned {level} starts", wanted_sites, actual_sites)
            for clippy in (False, True):
                report = check(root, before, {LINT}, expected_driver, messages=True, clippy=clippy)
                changed = check(root, after, {LINT}, edited_driver, messages=True, clippy=clippy)
                restored = check(root, before, {LINT}, expected_driver,
                                 messages=True, clippy=clippy)
                edits(root, (before, report), (after, changed), (before, restored), clippy=clippy)
    print("Original rc_buffer controls and one-site served reversal matched.")


if __name__ == "__main__":
    main()
