"""Check direct standard dbg calls and test-only exemptions against Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from rule_controls import BINARY, Finding, check, driver, locations, package, require

LINT = "clippy::dbg_macro"
SOURCE = """#![warn(clippy::dbg_macro)]
use std::dbg as inspect;
fn ordinary() {
    dbg!(); // warn
    let _ = std::dbg!(1, 2); // warn
    let _ = inspect!(3) + 4; // warn
}
#[deny(clippy::dbg_macro)]
fn strict() { dbg!(5); } // deny
#[allow(clippy::dbg_macro)]
fn quiet() { dbg!(6); }
#[cfg(any())]
fn disabled() { dbg!(7); }
fn shadowed() {
    macro_rules! dbg { () => { () }; }
    dbg!();
}
#[test]
fn smoke() { dbg!(8); } // test
#[cfg(test)]
mod tests {
    pub fn helper() { dbg!(9); } // test
}
"""
DEFAULT = "fn main() { dbg!(10); }\n"


def pinned(directory, allow):
    config = f"allow-dbg-in-tests = {allow}\n"
    (directory / "clippy.toml").write_text(config)
    result = driver(directory, SOURCE, {LINT}, test_target="main.rs")
    expected = Counter()
    for number, line in enumerate(SOURCE.splitlines(), 1):
        _, _, mark = line.partition("// ")
        if mark in {"warn", "deny"} or (mark == "test" and allow == "false"):
            token = next(name for name in ("std::dbg!", "inspect!", "dbg!") if name in line)
            severity = "error" if mark == "deny" else "warning"
            expected[Finding(LINT, "main.rs", number, line.index(token) + 1, severity)] += 1
    require("test configuration and direct call sites", expected, locations(result))
    return config, result


def main():
    with TemporaryDirectory(dir="scratch") as tmp:
        folder = Path(tmp).resolve()
        root = package(folder)
        default = driver(folder, DEFAULT, {LINT})
        require("disabled by default", Counter(), locations(default))
        for profile in (False, True):
            check(root, DEFAULT, {LINT}, default, clippy=profile)
        manifest = root / "Cargo.toml"
        manifest.write_text(manifest.read_text().replace("[[bin]]", "[[test]]")
                            .replace("test=false", "test=true"))
        controls = [pinned(folder, value) for value in ("false", "true")]
        config = root / "clippy.toml"
        for profile in (False, True):
            states = []
            for text, expected in controls:
                config.write_text(text)
                report = check(root, SOURCE, {LINT}, expected, messages=True, clippy=profile)
                states.append((text, report))
            compare_served(BINARY, root, folder / "cache", config,
                           [*states, states[0]], clippy=profile)
    print("Direct dbg controls and test exemptions matched in both profiles")


if __name__ == "__main__":
    main()
