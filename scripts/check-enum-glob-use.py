"""Compare original enum glob controls with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "clippy::enum_glob_use"
SOURCE = '''#![allow(dead_code)]
#![warn(clippy::enum_glob_use)]
use std::cmp::Ordering::*;
enum Choice { First, Second }
use self::Choice::*;
mod nested {
    use crate::Choice::*;
    fn selected() { let _ = First; }
}
mod other { pub enum State { Ready } }
use other::*;
use Choice::First;
mod exports { #[expect(unused_imports)] pub use std::cmp::Ordering::*; }
fn main() { let _ = (Less, First); }
'''


def main() -> None:
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        observed = driver(folder, SOURCE, {LINT})
        expected = Counter({
            Finding(LINT, "main.rs", 3, 1, "warning"): 1,
            Finding(LINT, "main.rs", 5, 1, "warning"): 1,
            Finding(LINT, "main.rs", 7, 5, "warning"): 1,
        })
        require("exact enum glob locations, levels and count", expected, locations(observed))
        root = package(folder)
        report = check(root, SOURCE, {LINT}, observed, messages=True)
        compat = check(root, SOURCE, {LINT}, observed, messages=True, clippy=True)
        fixed = SOURCE.replace("use self::Choice::*;", "use Choice::First;")
        remaining = Counter({site: count for site, count in expected.items() if site.line != 5})
        fixed_report = check(root, fixed, {LINT}, remaining, messages=True)
        edits(root, (SOURCE, report), (fixed, fixed_report), clippy=False)
        fixed_compat = check(root, fixed, {LINT}, remaining, messages=True, clippy=True)
        edits(root, (SOURCE, compat), (fixed, fixed_compat), clippy=True)
        default_source = SOURCE.replace("#![warn(clippy::enum_glob_use)]\n", "")
        require("default allow", Counter(), locations(driver(folder, default_source, {LINT})))
        denied = SOURCE.replace("#![warn(clippy::enum_glob_use)]", "#![deny(clippy::enum_glob_use)]")
        denied_findings = driver(folder, denied, {LINT})
        require("explicit deny", Counter({Finding(site.lint, site.path, site.line, site.column, "error"): count
                                          for site, count in expected.items()}), locations(denied_findings))
        suppressed = SOURCE.replace("use self::Choice::*;", "#[allow(clippy::enum_glob_use)] use self::Choice::*;")
        require("local suppression", Counter({site: count for site, count in expected.items() if site.line != 5}),
                locations(driver(folder, suppressed, {LINT})))
        print("pinned Clippy confirms private enum glob controls and negatives")


if __name__ == "__main__":
    main()
