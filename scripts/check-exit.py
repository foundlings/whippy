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
#[allow(clippy::exit)]
fn locally_allowed() {
    std::process::exit(8);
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
fn second() { std::process::exit(2); }
struct Service;
impl Service {
    fn quit() {
        std::process::exit(9);
    }
    fn main() { std::process::exit(9); }
}
'''
CLEAN = r'''#![allow(dead_code)]
fn stop() {
    ()
}
fn main() {
    std::process::exit(0);
}
#[allow(clippy::exit)]
fn locally_allowed() {
    ()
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
struct Service;
impl Service {
    fn quit() {
        ()
    }
    fn main() { std::process::exit(9); }
}
'''
WARNED = "#![warn(clippy::exit)]\n" + SOURCE
CLEAN_WARNED = "#![warn(clippy::exit)]\n" + CLEAN
PINNED_LOCATIONS = (
    ("tests/exit1.rs", "// original control shape\n#![warn(clippy::exit)]\n\nfn not_main() {\n    if true {\n        std::process::exit(4);\n    }\n}\n", 6, 9, False),
    ("tests/exit1_compile_flag_test.rs", "// test target\n#![warn(clippy::exit)]\n\nfn not_main() {\n    if true {\n        std::process::exit(4);\n    }\n}\n", 6, 9, True),
    ("tests/exit2.rs", "#![warn(clippy::exit)]\n\nfn also_not_main() {\n    std::process::exit(3);\n}\n", 4, 5, False),
    ("tests/exit2_compile_flag_test.rs", "// test target\n#![warn(clippy::exit)]\n\nfn also_not_main() {\n    std::process::exit(3);\n}\n", 5, 5, True),
)


def main():
    with TemporaryDirectory() as directory:
        root = package(Path(directory))
        default_oracle = driver(root.parent, SOURCE, NAMES)
        require("exit defaults to allow", Counter(), locations(default_oracle))
        check(root, SOURCE, NAMES, default_oracle)
        check(root, SOURCE, NAMES, default_oracle, clippy=True)
        oracle = driver(root.parent, WARNED, NAMES)
        expected = Counter({
            Finding(NAME, "main.rs", 4, 5, "warning"): 1,
            Finding(NAME, "main.rs", 34, 15, "warning"): 1,
        })
        require("pinned exit locations, level and multiplicity", expected, locations(oracle))
        clean_oracle = driver(root.parent, CLEAN_WARNED, NAMES)
        require("clean source has no exit findings", Counter(), locations(clean_oracle))

        for compat in (False, True):
            original = check(root, WARNED, NAMES, oracle, clippy=compat)
            changed = check(root, CLEAN_WARNED, NAMES, clean_oracle, clippy=compat)
            edits(root, (WARNED, original), (CLEAN_WARNED, changed), clippy=compat)

        allowed = "#![allow(clippy::exit)]\n" + SOURCE
        allowed_oracle = driver(root.parent, allowed, NAMES)
        require("default allow attribute suppresses exit", Counter(), locations(allowed_oracle))
        check(root, allowed, NAMES, allowed_oracle)
        check(root, allowed, NAMES, allowed_oracle, clippy=True)

        denied = "#![deny(clippy::exit)]\n" + SOURCE
        denied_oracle = driver(root.parent, denied, NAMES)
        denied_expected = Counter({
            Finding(NAME, "main.rs", 4, 5, "error"): 1,
            Finding(NAME, "main.rs", 34, 15, "error"): 1,
        })
        require("explicit deny escalates exit", denied_expected, locations(denied_oracle))
        check(root, denied, NAMES, denied_oracle)
        check(root, denied, NAMES, denied_oracle, clippy=True)

        (root / "tests").mkdir()
        for target, text, line, column, is_test in PINNED_LOCATIONS:
            driver_root = Path(directory) / target.replace("/", "_")
            (driver_root / "tests").mkdir(parents=True)
            driver_target = target if is_test else "main.rs"
            expected_site = Finding(NAME, driver_target, line, column, "warning")
            pinned = driver(
                driver_root,
                text if is_test else text + "fn main() {}\n",
                NAMES,
                test_target=driver_target if is_test else None,
            )
            require(f"pinned original location {target}", Counter({expected_site: 1}), locations(pinned))
            expected_sites = pinned
            if not is_test:
                expected_sites = Counter({
                    (site._replace(path=target), message): count
                    for (site, message), count in expected_sites.items()
                })
            for prior in (root / "tests").glob("exit*.rs"):
                prior.unlink()
            (root / target).write_text(text)
            check(root, "fn main() {}", NAMES, expected_sites)
            check(root, "fn main() {}", NAMES, expected_sites, clippy=True)
        print("direct exit controls, main and shadow exclusions, levels, both profiles and served reversal matched")


if __name__ == "__main__":
    main()
