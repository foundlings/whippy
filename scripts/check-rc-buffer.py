"""Compare original reference-counted buffer controls with Clippy and Whippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::rc_buffer"
SOURCE = Path("corpus/typed/rc_buffer.rs").read_text()
SCRATCH = Path("scratch")


def marked(source, level):
    findings = Counter()
    for number, line in enumerate(source.splitlines(), 1):
        if "// lint-error" not in line:
            continue
        start = line.find("std::rc::Rc<")
        if start < 0:
            start = line.find("std::sync::Arc<")
        if start < 0:
            start = line.find("Rc<")
        if start < 0:
            start = line.find("Arc<")
        if start < 0:
            raise ValueError(("missing marked wrapper", number, line))
        findings[Finding(LINT, "main.rs", number, start + 1, level)] += 1
    return findings


def main():
    SCRATCH.mkdir(exist_ok=True)
    original = marked(SOURCE, "error")
    require("explicit original marker count", 18, sum(original.values()))
    edited = SOURCE.replace("bytes: Rc<Vec<u8>>, // lint-error", "bytes: Rc<[u8]>,", 1)
    fixed = marked(edited, "error")
    require("explicit one-site repair count", 17, sum(fixed.values()))

    for level in ("warn", "deny"):
        before = SOURCE.replace("#![deny(clippy::rc_buffer)]", f"#![{level}(clippy::rc_buffer)]", 1)
        after = edited.replace("#![deny(clippy::rc_buffer)]", f"#![{level}(clippy::rc_buffer)]", 1)
        with TemporaryDirectory(dir=SCRATCH) as temporary:
            folder = Path(temporary).resolve()
            driver_folder = folder / "driver"
            driver_folder.mkdir()
            root = package(folder)
            expected_driver = driver(driver_folder, before, {LINT})
            edited_driver = driver(driver_folder, after, {LINT})
            actual_sites = locations(expected_driver)
            wanted_sites = marked(before, "warning" if level == "warn" else "error")
            require(f"pinned {level} starts", wanted_sites, actual_sites)
            require(f"pinned {level} after repair",
                    marked(after, "warning" if level == "warn" else "error"),
                    locations(edited_driver))
            for clippy in (False, True):
                report = check(root, before, {LINT}, expected_driver, messages=True, clippy=clippy)
                changed = check(root, after, {LINT}, edited_driver, messages=True, clippy=clippy)
                restored = check(root, before, {LINT}, expected_driver,
                                 messages=True, clippy=clippy)
                edits(root, (before, report), (after, changed), (before, restored), clippy=clippy)
    print("Original rc_buffer controls and one-site served reversal matched.")


if __name__ == "__main__":
    main()
