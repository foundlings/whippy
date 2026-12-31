"""Compare written private inline-module glob imports with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from rule_controls import check, driver, edits, locations, package, require

NAME = "clippy::wildcard_imports"
NAMES = {NAME}
ORIGINAL = '''
#![warn(clippy::wildcard_imports)]
mod exports {
    pub fn value() -> u8 { 1 }
}
use crate::exports::*;
fn main() { let _ = value(); }
'''
RELATIVE = ORIGINAL.replace("crate::exports", "exports")
QUALIFIER = '''
#![warn(clippy::wildcard_imports)]
mod units { pub mod inner_mod { pub fn foo() {} } }
use crate::units::*;
fn main() { inner_mod::foo(); }
'''
NEGATIVE = '''
#![warn(clippy::wildcard_imports)]
mod prelude { pub fn prelude_value() -> u8 { 1 } }
use crate::prelude::*;
mod colors { pub enum Color { Red, Blue } }
use crate::colors::*;
use crate::colors::Color::*;
mod tests {
    pub fn helper() {}
    mod tests { use super::*; #[test] fn test() { helper(); } }
}
use crate::tests::*;
mod public_api { pub use crate::exports::*; }
mod exports { pub fn value() -> u8 { 1 } }
fn main() { let _ = colors::Color::Red; let _ = Red; let _ = prelude_value(); }
'''


def main():
    default = ORIGINAL.replace("#![warn(clippy::wildcard_imports)]", "")
    denied = ORIGINAL.replace("#![warn(", "#![deny(")
    suppressed = ORIGINAL.replace("use crate::exports::*;", "#[allow(clippy::wildcard_imports)] use crate::exports::*;")
    edited = ORIGINAL.replace("use crate::exports::*;", "use crate::exports::value;")
    cases = (
        (ORIGINAL, 6, "warning"), (RELATIVE, 6, "warning"),
        (QUALIFIER, 4, "warning"), (denied, 6, "error"),
        (default, None, None), (suppressed, None, None),
        (NEGATIVE, None, None), (edited, None, None),
    )
    for edition in (2015, 2024):
        with tempfile.TemporaryDirectory(dir="scratch") as work:
            folder = Path(work).resolve()
            root = package(folder, edition=edition)
            references = {}
            for text, line, level in cases:
                reference = driver(folder, text, NAMES, edition=edition)
                expected = Counter() if line is None else Counter({Finding(NAME, "main.rs", line, 5, level): 1})
                require("pinned module glob positions", expected, locations(reference))
                references[text] = reference
            for profile in (False, True):
                reports = {text: check(root, text, NAMES, messages, clippy=profile)
                           for text, messages in references.items()}
                edits(root, (ORIGINAL, reports[ORIGINAL]), (edited, reports[edited]), clippy=profile)


if __name__ == "__main__":
    main()
