"""Compare written visibility, module and import forms with Clippy."""
import tempfile
from collections import Counter
from pathlib import Path

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SOURCE = """#![allow(unused, clippy::useless_attribute)]
#![warn(clippy::pub_with_shorthand, clippy::pub_use, clippy::unnecessary_self_imports)]
#![deny(clippy::pub_without_shorthand)]
use std as standard;
use {core};
use core::fmt as formatting;
pub use std::fmt::{self as printing};
pub(crate) use std::mem;
use std::io::{self, Read};
pub(self) fn private() {}
pub(in self) fn explicit_private() {}
pub fn open() {}
mod quartz {
    pub(super) fn shared() {}
    pub(in super) fn explicit_shared() {}
    mod quartz {
        pub(in crate::quartz) fn visible_to_parent() {}
    }
    mod slate {}
}
mod choices {
    use {std, core as alternative};
    use std::path::Path;
    fn guarded() { use core; }
}
mod path_users {
    use std;
    fn sample() { let _ = self::std::fmt::Error; }
}
#[allow(clippy::single_component_path_imports)]
use core as _;

#[allow(clippy::needless_pub_self, clippy::pub_with_shorthand)]
pub(self) fn quiet() {}
#[allow(clippy::pub_without_shorthand)]
pub(in crate) fn quiet_explicit() {}
#[allow(clippy::pub_use, clippy::unnecessary_self_imports)]
pub use std::rc::{self as quiet_rc};
mod quiet_module {
    #[allow(clippy::module_inception)]
    mod quiet_module {}
}
mod quiet_import {
    #[allow(clippy::single_component_path_imports)]
    use std;
}
mod nested {
    mod stone {
        pub mod mineral {}
        pub mod crystal {}
    }
    use stone::{mineral::{self}, crystal::{self as gem}};
}
mod isolated { use std; }
fn main() {}
"""

SITES = [
    ("single_component_path_imports", 5, 6, "warning"),
    ("pub_use", 7, 1, "warning"),
    ("unnecessary_self_imports", 7, 1, "warning"),
    ("pub_with_shorthand", 8, 1, "warning"),
    ("needless_pub_self", 10, 1, "warning"),
    ("pub_with_shorthand", 10, 1, "warning"),
    ("needless_pub_self", 11, 1, "warning"),
    ("pub_without_shorthand", 11, 1, "error"),
    ("pub_with_shorthand", 14, 5, "warning"),
    ("pub_without_shorthand", 15, 5, "error"),
    ("module_inception", 16, 5, "warning"),
    ("single_component_path_imports", 22, 10, "warning"),
    ("unnecessary_self_imports", 52, 17, "warning"),
    ("unnecessary_self_imports", 52, 34, "warning"),
    ("single_component_path_imports", 54, 16, "warning"),
]


def main():
    names = {"clippy::" + name for name, _, _, _ in SITES}
    expected = Counter(Finding("clippy::" + name, "main.rs", line, col, level)
                       for name, line, col, level in SITES)
    changed = (SOURCE.replace("mod quartz {\n        pub", "mod jasper {\n        pub")
               .replace("use {core};", "use core as local_core;"))
    revised = Counter({site: count for site, count in expected.items()
                       if site.line not in {5, 16}})
    with tempfile.TemporaryDirectory() as folder:
        directory = Path(folder)
        original_driver = driver(directory, SOURCE, names)
        changed_driver = driver(directory, changed, names)
        require("pinned Clippy starts and levels", expected, locations(original_driver))
        require("edited Clippy starts and levels", revised, locations(changed_driver))
        root = package(directory)
        original_report = check(root, SOURCE, names, original_driver)
        edited_report = check(root, changed, names, changed_driver)
        check(root, SOURCE, names, original_driver, clippy=True)
        check(root, changed, names, changed_driver, clippy=True)
        edits(root, (SOURCE, original_report), (changed, edited_report))
    print("seven visibility and import rules match Clippy across levels and edits")


if __name__ == "__main__":
    main()
