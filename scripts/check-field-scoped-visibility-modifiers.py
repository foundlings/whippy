"""Compare written scoped field visibility with pinned Clippy and served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, primary_ranges, require

LINT = "clippy::field_scoped_visibility_modifiers"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = """#![warn(clippy::field_scoped_visibility_modifiers)]
mod allowed {
pub mod scope {
pub struct Named {
    pub(crate) crate_field: u8,
    pub(super) super_field: u8,
    pub(in crate::allowed) path_field: u8,
    pub public_field: u8,
    private_field: u8,
    pub(self) self_field: u8,
}
struct Tuple(pub(crate) u8, pub(in super) u8, pub u8, u8, pub(self) u8);
mod nested {
    pub struct Local { pub(in self) field: u8 }
    pub mod child { pub struct Child { pub(in super) field: u8 } }
}
    enum E { Variant { field: u8 } }
union U { field: u8 }
}
}
mod ordinary { pub(crate) struct Module; }
fn main() {}
"""


def leveled(source, level):
    return source.replace("#![warn(clippy::field_scoped_visibility_modifiers)]", f"#![{level}(clippy::field_scoped_visibility_modifiers)]", 1)


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        baseline = leveled(SOURCE, "warn")
        ranges = Counter()
        oracle = driver(folder, baseline, NAMES, primary_ranges=ranges)
        require("pinned warning field count", 6, sum(locations(oracle).values()))
        for level in ("warn", "deny", "allow"):
            source = leveled(SOURCE, level)
            pinned_ranges = Counter()
            expected = driver(folder, source, NAMES, primary_ranges=pinned_ranges)
            for clippy in (False, True):
                report = check(root, source, NAMES, expected, clippy=clippy)
                require(f"{level} Whippy exact primary visibility ranges", pinned_ranges, primary_ranges(report, NAMES))
            if level == "warn":
                require("pinned exact primary visibility ranges", ranges, pinned_ranges)

        no_visibility = baseline.replace("pub(crate) crate_field", "crate_field")
        no_visibility_driver = driver(folder, no_visibility, NAMES)
        for clippy in (False, True):
            before = check(root, baseline, NAMES, oracle, clippy=clippy)
            after = check(root, no_visibility, NAMES, no_visibility_driver, clippy=clippy)
            edits(root, (baseline, before), (no_visibility, after), (baseline, before), clippy=clippy)
    print("Written scoped field visibility ranges and served reversal matched")


if __name__ == "__main__":
    main()
