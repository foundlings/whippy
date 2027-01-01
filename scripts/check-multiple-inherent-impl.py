"""Compare written impl blocks and active test partitions to the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from clippy_tree import CACHE
from project_edits import scan_groups
from rule_controls import check, driver, edits, package, primary_ranges, require

LINT = "clippy::multiple_inherent_impl"
SOURCE = """#![warn(clippy::multiple_inherent_impl)]
struct Root;
impl Root {}
mod child {
    struct Root;
    impl Root {}
    impl super::Root {}
}
trait Marker {}
impl Marker for Root {}
struct Tagged<T>(T);
impl Tagged<u8> {}
impl Tagged<u32> {}
impl Tagged<u8> {}
#[allow(clippy::multiple_inherent_impl)]
impl Tagged<u8> {}
#[expect(clippy::multiple_inherent_impl)]
impl Tagged<u8> {}
#[cfg(test)]
impl Root {}
#[cfg(test)]
impl Root {}
fn main() {}
"""


def compare(folder, root, source, test, count):
    spans, fixes = Counter(), Counter()
    options = ("--cfg", "test") if test else ()
    expected = driver(folder, source, {LINT}, options=options,
                      primary_ranges=spans, suggestions=fixes)
    require("pinned count", count, expected.total())
    require("pinned no suggestions", Counter(), fixes)
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("full impl ranges", spans, primary_ranges(report, {LINT}))
    for row in report["diagnostics"]:
        if row["code"] == LINT:
            require("no suggestions", [], list(scan_groups(row, lambda path: path)))
    return source, report


def main():
    for test in (False, True):
        with TemporaryDirectory(dir="scratch") as directory:
            folder = Path(directory).resolve()
            root = package(folder)
            if test:
                manifest = root / "Cargo.toml"
                manifest.write_text(manifest.read_text().replace("[[bin]]", "[[test]]")
                                    .replace("test=false", "test=true"))
            else:
                compare(folder, root, (CACHE / "ui/impl.rs").read_text(), False, 10)
            compare(folder, root, (CACHE / "ui/multiple_inherent_impl_cfg.rs").read_text(),
                    test, 5 if test else 2)
            before = compare(folder, root, SOURCE, test, 3 if test else 2)
            changed = SOURCE.replace("impl super::Root {}", "")
            after = compare(folder, root, changed, test, 2 if test else 1)
            edits(root, before, after, clippy=True)


if __name__ == "__main__":
    main()
