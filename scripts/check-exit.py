"""Compare direct process exit calls with pinned Clippy and served Whippy scans."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import Finding, check, driver, edits, locations, package, require

NAME = "clippy::exit"
NAMES = {NAME}
SOURCE = r'''#![allow(dead_code)]
fn stop() {
    std::process::exit(4);
}
fn main() {
    std::process::exit(0);
}
mod nested {
    fn main() {
        std::process::exit(0);
    }
}
mod shadowed {
    mod std {
        pub mod process {
            pub fn exit(_: i32) {}
        }
    }
    fn stop() {
        std::process::exit(4);
    }
}
fn lookalike() {
    process::exit(3);
}
mod process {
    pub fn exit(_: i32) {}
}
'''
CLEAN = r'''#![allow(dead_code)]
fn stop() {
    Ok::<(), i32>(())
}
fn main() {
    std::process::exit(0);
}
mod nested {
    fn main() {
        std::process::exit(0);
    }
}
mod shadowed {
    mod std {
        pub mod process {
            pub fn exit(_: i32) {}
        }
    }
    fn stop() {
        std::process::exit(4);
    }
}
fn lookalike() {
    process::exit(3);
}
mod process {
    pub fn exit(_: i32) {}
}
'''


def main():
    with TemporaryDirectory() as directory:
        root = package(Path(directory))
        oracle = driver(root.parent, SOURCE, NAMES)
        expected = Counter({
            Finding(NAME, "main.rs", 3, 5, "warning"): 1,
        })
        require("pinned exit locations, level and multiplicity", expected, locations(oracle))
        clean_oracle = driver(root.parent, CLEAN, NAMES)
        require("clean source has no exit findings", Counter(), locations(clean_oracle))

        for compat in (False, True):
            original = check(root, SOURCE, NAMES, oracle, clippy=compat)
            changed = check(root, CLEAN, NAMES, clean_oracle, clippy=compat)
            edits(root, (SOURCE, original), (CLEAN, changed), clippy=compat)

        allowed = "#![allow(clippy::exit)]\n" + SOURCE
        allowed_oracle = driver(root.parent, allowed, NAMES)
        require("default allow attribute suppresses exit", Counter(), locations(allowed_oracle))
        check(root, allowed, NAMES, allowed_oracle)
        check(root, allowed, NAMES, allowed_oracle, clippy=True)

        denied = "#![deny(clippy::exit)]\n" + SOURCE
        denied_oracle = driver(root.parent, denied, NAMES)
        denied_expected = Counter({Finding(NAME, "main.rs", 4, 5, "error"): 1})
        require("explicit deny escalates exit", denied_expected, locations(denied_oracle))
        check(root, denied, NAMES, denied_oracle)
        check(root, denied, NAMES, denied_oracle, clippy=True)
        print("direct exit controls, main and shadow exclusions, levels, both profiles and served reversal matched")


if __name__ == "__main__":
    main()
