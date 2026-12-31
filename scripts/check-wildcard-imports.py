from collections import Counter
"""Compare written private inline-module glob imports with pinned Clippy."""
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
mod prelude { pub fn prelude_value() -> u8 { 1 } }
use crate::prelude::*;
mod colors { pub enum Color { Red, Blue } }
use crate::colors::*;
use crate::colors::Color::*;
mod tests {
    pub fn helper() {}
    mod child { use super::*; fn test() { helper(); } }
}
use crate::tests::*;
mod public_api { pub use crate::exports::*; }
mod exports { pub fn value() -> u8 { 1 } }
fn main() { let _ = colors::Color::Red; let _ = Red; let _ = prelude_value(); }
'''


def verify(folder):
    root = package(folder, edition=2015)
    reference = driver(folder, ORIGINAL, NAMES, edition=2015, options=("-W", NAME))
    expected = locations(reference)
    require("original inline-module wildcard import", 1, sum(expected.values()))
    original = check(root, ORIGINAL, NAMES, reference)
    default = ORIGINAL.replace("#![warn(clippy::wildcard_imports)]\n", "")
    check(root, default, NAMES, Counter())
    check(root, default, NAMES, Counter(), clippy=True)
    for profile in (False, True):
        check(root, ORIGINAL, NAMES, reference, clippy=profile)
    relative_reference = driver(folder, RELATIVE, NAMES, edition=2015, options=("-W", NAME))
    check(root, RELATIVE, NAMES, relative_reference)
    check(root, RELATIVE, NAMES, relative_reference, clippy=True)
    qualifier_reference = driver(folder, QUALIFIER, NAMES, edition=2015, options=("-W", NAME))
    check(root, QUALIFIER, NAMES, qualifier_reference)
    check(root, QUALIFIER, NAMES, qualifier_reference, clippy=True)

    for text in (NEGATIVE, ORIGINAL.replace("use crate::exports::*;", "#[allow(clippy::wildcard_imports)]\nuse crate::exports::*;")):
        control = driver(folder, text, NAMES, edition=2015, options=("-W", NAME))
        check(root, text, NAMES, control)
        check(root, text, NAMES, control, clippy=True)

    denied = ORIGINAL.replace("mod exports", "#![deny(clippy::wildcard_imports)]\nmod exports", 1)
    denied_reference = driver(folder, denied, NAMES, edition=2015, options=("-D", NAME))
    denied_expected = Counter(
        {Finding(site.lint, site.path, site.line, site.column, "error"): count for site, count in expected.items()}
    )
    require("explicit deny severity", denied_expected, locations(denied_reference))
    check(root, denied, NAMES, denied_reference)
    check(root, denied, NAMES, denied_reference, clippy=True)

    edited = ORIGINAL.replace("use crate::exports::*;", "use crate::exports::value;")
    changed_reference = driver(folder, edited, NAMES, edition=2015, options=("-W", NAME))
    changed = check(root, edited, NAMES, changed_reference)
    edits(root, original, changed)
    edits(root, original, changed, clippy=True)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="scratch") as work:
        verify(Path(work).resolve())
