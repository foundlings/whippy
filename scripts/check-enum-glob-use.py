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
use Choice::Second;
mod exports { #[expect(unused_imports)] pub use std::cmp::Ordering::*; }
fn main() { let _ = (Less, First, Second); }
'''
SHADOW_SOURCE = '''#![allow(dead_code)]
#![warn(clippy::enum_glob_use)]
enum Choice { First, Second }
use self::Choice::*;
use Choice::First;
fn main() { let _ = First; }
'''


def main() -> None:
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        observed = driver(folder, SOURCE, {LINT})
        expected = Counter({
            Finding(LINT, "main.rs", 3, 5, "warning"): 1,
            Finding(LINT, "main.rs", 5, 5, "warning"): 1,
            Finding(LINT, "main.rs", 7, 9, "warning"): 1,
        })
        require("exact enum glob locations, levels and count", expected, locations(observed))
        root = package(folder)
        report = check(root, SOURCE, {LINT}, observed, messages=True)
        compat = check(root, SOURCE, {LINT}, observed, messages=True, clippy=True)
        fixed = SOURCE.replace("use self::Choice::*;", "use Choice::First;")
        fixed_findings = driver(folder, fixed, {LINT})
        remaining = Counter({site: count for site, count in expected.items() if site.line != 5})
        require("served fix removes only the self glob", remaining, locations(fixed_findings))
        fixed_report = check(root, fixed, {LINT}, fixed_findings, messages=True)
        edits(root, (SOURCE, report), (fixed, fixed_report), clippy=False)
        fixed_compat = check(root, fixed, {LINT}, fixed_findings, messages=True, clippy=True)
        edits(root, (SOURCE, compat), (fixed, fixed_compat), clippy=True)
        shadow = driver(folder, SHADOW_SOURCE, {LINT})
        require("explicit variant import shadows unused glob", Counter(), locations(shadow))
        check(root, SHADOW_SOURCE, {LINT}, shadow, messages=True)
        check(root, SHADOW_SOURCE, {LINT}, shadow, messages=True, clippy=True)
        default_source = SOURCE.replace("#![warn(clippy::enum_glob_use)]\n", "")
        default_findings = driver(folder, default_source, {LINT})
        require("default allow", Counter(), locations(default_findings))
        check(root, default_source, {LINT}, default_findings, messages=True)
        check(root, default_source, {LINT}, default_findings, messages=True, clippy=True)
        denied = SOURCE.replace("#![warn(clippy::enum_glob_use)]", "#![deny(clippy::enum_glob_use)]")
        denied_findings = driver(folder, denied, {LINT})
        denied_expected = Counter({Finding(site.lint, site.path, site.line, site.column, "error"): count
                                   for site, count in expected.items()})
        require("explicit deny", denied_expected, locations(denied_findings))
        check(root, denied, {LINT}, denied_findings, messages=True)
        check(root, denied, {LINT}, denied_findings, messages=True, clippy=True)
        suppressed = SOURCE.replace("use self::Choice::*;", "#[allow(clippy::enum_glob_use)] use self::Choice::*;")
        suppressed_expected = Counter({site: count for site, count in expected.items() if site.line != 5})
        suppressed_findings = driver(folder, suppressed, {LINT})
        require("local suppression", suppressed_expected, locations(suppressed_findings))
        check(root, suppressed, {LINT}, suppressed_findings, messages=True)
        check(root, suppressed, {LINT}, suppressed_findings, messages=True, clippy=True)
        print("pinned Clippy confirms private enum glob controls and negatives")


if __name__ == "__main__":
    main()
