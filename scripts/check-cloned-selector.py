"""Compare iter_cloned_collect group selection with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, locations, package, require

LINT = "clippy::iter_cloned_collect"
NAMES = {LINT, "unfulfilled_lint_expectations"}
SOURCE = """{attributes}
fn main() {
    let values = [1i32];
    let _: Vec<i32> = values.iter().cloned().collect();
}
"""
CASES = (
    ("default", "", "warning"),
    ("allow style", "#![allow(clippy::style)]", None),
    ("allow perf", "#![allow(clippy::perf)]", "warning"),
    ("deny style", "#![deny(clippy::style)]", "error"),
    ("allow all", "#![allow(clippy::all)]", None),
    ("explicit warn after allow style",
     "#![allow(clippy::style)]\n#![warn(clippy::iter_cloned_collect)]", "warning"),
)


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        driver_folder = folder / "driver"
        driver_folder.mkdir()
        root = package(folder)
        for name, attributes, level in CASES:
            source = SOURCE.replace("{attributes}", attributes)
            pinned = driver(driver_folder, source, NAMES)
            actual = Counter({site: count for site, count in locations(pinned).items()
                              if site.lint == LINT})
            require(f"pinned {name} count", 0 if level is None else 1,
                    sum(actual.values()))
            if level is not None and any(site.level != level for site in actual):
                raise ValueError((f"pinned {name} level", actual, level))
            observed = check(root, source, NAMES, pinned, clippy=True)
            require(f"Whippy {name} count", 0 if level is None else 1,
                    sum(1 for row in observed["diagnostics"] if row["code"] == LINT))
    print("iter_cloned_collect selector controls matched Rust 1.100 Clippy.")


if __name__ == "__main__":
    main()
