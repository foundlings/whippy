"""Compare useless lint attributes on extern crate items with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::useless_attribute"
NAMES = {LINT}
SOURCE = r'''#![warn(clippy::useless_attribute)]
#![allow(dead_code)]

#[allow(unused_variables)]
extern crate core as base;

#[cfg_attr(clippy, allow(unused_variables))]
extern crate core as conditional_base;

#[allow(unused_imports)]
#[macro_use]
extern crate core as macro_base;

#[allow(unused_extern_crates)]
extern crate core as exempt_base;

#[allow(clippy::useless_attribute)]
mod locally_suppressed {
    #[allow(unused_variables)]
    extern crate core as suppressed_base;
}

#[allow(unused_variables)]
fn ordinary_item() {}

#[allow(unused_imports)]
use std::fmt;

fn main() {}
'''
CLEAN = r'''#![warn(clippy::useless_attribute)]
#![allow(dead_code)]

extern crate core as base;

#[cfg_attr(not(clippy), allow(unused_variables))]
extern crate core as conditional_base;

#[allow(unused_imports)]
#[macro_use]
extern crate core as macro_base;

#[allow(unused_extern_crates)]
extern crate core as exempt_base;

fn ordinary_item() {}

#[allow(unused_imports)]
use std::fmt;

fn main() {}
'''


def expected_for(reference: Path, source: str) -> Counter:
    pinned = driver(reference, source, NAMES)
    expected_sites = Counter({4: 1, 7: 1})
    require("pinned extern crate primary starts", expected_sites,
            Counter(site.line for site in locations(pinned).elements()))
    return pinned


def main() -> None:
    with TemporaryDirectory(dir="scratch") as directory:
        reference = Path(directory).resolve()
        root = package(reference)
        original = {}
        expected = expected_for(reference, SOURCE)
        for clippy in (False, True):
            original[clippy] = check(root, SOURCE, NAMES, expected, messages=True, clippy=clippy)

        for clippy in (False, True):
            clean_expected = driver(reference, CLEAN, NAMES)
            require("quiet clean extern crate control", Counter(), locations(clean_expected))
            changed = check(root, CLEAN, NAMES, clean_expected, messages=True, clippy=clippy)
            edits(root, (SOURCE, original[clippy]), (CLEAN, changed), clippy=clippy)

        suppressed = SOURCE.replace("#![warn(", "#![allow(", 1)
        suppressed_expected = driver(reference, suppressed, NAMES)
        require("lint level suppression", Counter(), locations(suppressed_expected))
        check(root, suppressed, NAMES, suppressed_expected)
        check(root, suppressed, NAMES, suppressed_expected, clippy=True)
        print("matched direct, cfg_attr, exemptions, local and crate suppression, and served reversals")


if __name__ == "__main__":
    main()
