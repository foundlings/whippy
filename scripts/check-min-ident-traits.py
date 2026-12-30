"""Compare written trait implementation identifiers with pinned Clippy."""
import argparse
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package

LINT = "clippy::min_ident_chars"
SOURCE = """#![warn(clippy::min_ident_chars)]
#![allow(dead_code, unused_variables)]
trait Present {
    fn t(&self, p: u32, q: u32);
}
struct Value;
impl Present for Value {
    fn t(&self, p: u32, g: u32) {
        let h = p + g;
    }
}
impl std::fmt::Display for Value {
    fn fmt(&self, g: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(g, "Value")
    }
}
impl std::fmt::Debug for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Value")
    }
}
impl Value {
    #[allow(clippy::min_ident_chars)]
    fn t(&self, g: u32) {}
}
fn main() {}
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fixture", type=Path)
    args = parser.parse_args()
    edited = SOURCE.replace("g: u32) {\n        let h = p + g;",
                            "q: u32) {\n        let h = p + q;")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        cases = (
            (False, SOURCE, {(4, 8), (4, 17), (4, 25), (8, 25), (9, 13), (13, 19)}),
            (False, edited, {(4, 8), (4, 17), (4, 25), (9, 13), (13, 19)}),
            (True, SOURCE, {(4, 8), (4, 17), (4, 25), (8, 8), (8, 17),
                            (8, 25), (9, 13), (13, 19), (18, 19)}),
        )
        reports = []
        for enabled, source, starts in cases:
            setting = f"min-ident-chars-lint-trait-impl = {str(enabled).lower()}\n"
            for target in (directory, root):
                (target / "clippy.toml").write_text(setting)
            expected = driver(directory, source, {LINT})
            found = locations(expected)
            observed = {(s.line, s.column) for s in found if s.level == "warning"}
            if found.total() != len(starts) or observed != starts:
                raise ValueError((enabled, starts, found))
            reports.append(check(root, source, {LINT}, expected, clippy=True))
        (root / "clippy.toml").write_text("min-ident-chars-lint-trait-impl = false\n")
        edits(root, (SOURCE, reports[0]), (edited, reports[1]), clippy=True)
    if args.fixture is not None:
        source = (args.fixture / "min_ident_chars.rs").read_text()
        settings = (args.fixture / "clippy.toml").read_text()
        with tempfile.TemporaryDirectory(dir="scratch") as folder:
            directory = Path(folder).resolve()
            root = package(directory)
            for workspace in (directory, root):
                (workspace / "clippy.toml").write_text(settings)
            expected = driver(directory, source, {LINT})
            starts = {(site.line, site.column) for site, _ in expected}
            if sum(expected.values()) != 5 or len(starts) != 5:
                raise ValueError(expected)
            check(root, source, {LINT}, expected, clippy=True)
            print("Pinned TOML fixture matched all five locations and levels.")
    print("Pinned trait implementation names and served reversal matched.")


if __name__ == "__main__":
    main()
