"""Compare branch, loop and parenthesis checks to Clippy on written Rust."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations
from nagz_differential import Finding, require

SOURCE = """#![allow(unused, clippy::if_same_then_else, clippy::never_loop)]
#![warn(clippy::collapsible_else_if, clippy::else_if_without_else, clippy::if_not_else,
        clippy::needless_else, clippy::needless_bool, clippy::bool_to_int_with_if,
        clippy::empty_loop, clippy::double_parens)]
fn touch() {}
fn take<T>(_: T) {}
fn branches(a: bool, b: bool, c: bool) {
    if a { touch(); } else { if b { touch(); } }
    if a { touch(); } else { touch(); if b { touch(); } }
    if a { touch(); } else {}
    if a { touch(); } else { /* retained */ }
    if a {} else if b {} else if c {}
    if a {} else if b {} else if c {} else {}
    if !a { touch(); } else { touch(); }
    if !a { touch(); } else if !b { touch(); } else { touch(); }
    take(if a { true } else { false });
    take(if a { a } else { false });
    take(if a { 1u8 } else { 0 });
    take(if a { touch(); 1 } else { 0 });
    take(((a)));
    take((a,b));
    let _ = (1 + 2) * 3;
}
fn spin() {
    'idle: loop {}
}
fn active() {
    loop { touch(); break; }
}
fn main() {}
fn balanced(a: bool, b: bool, c: bool) {
    if a { (if b { touch(); } else { touch(); }) }
    else { if c { touch(); } else { touch(); } }
}
"""

SITES = {
    "collapsible_else_if": [(8, 28)],
    "needless_else": [(10, 23), (13, 39)],
    "else_if_without_else": [(12, 31)],
    "if_not_else": [(14, 5)],
    "needless_bool": [(16, 10)],
    "bool_to_int_with_if": [(18, 10)],
    "empty_loop": [(25, 5)],
    "double_parens": [(20, 10)],
}
NAMES = {"clippy::" + name for name in SITES}


def expected(*, level="warning", omitted=None):
    return Counter({
        Finding("clippy::" + name, "main.rs", line, col, level): 1
        for name, positions in SITES.items() if name != omitted
        for line, col in positions
    })


def main():
    from rule_controls import package

    with TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        changed = SOURCE.replace("take(if a { 1u8 } else { 0 });",
                                 "take(if a { 2u8 } else { 0 });")
        variants = [
            (SOURCE, expected()),
            (changed, expected(omitted="bool_to_int_with_if")),
            (SOURCE.replace("fn touch()", "#![allow(clippy::all, clippy::pedantic, "
                            "clippy::else_if_without_else)]\nfn touch()"), Counter()),
            (SOURCE.replace("fn touch()", "#![deny(warnings)]\nfn touch()"),
             Counter({site._replace(line=site.line + 1): count
                      for site, count in expected(level="error").items()})),
        ]
        oracle = []
        for text, want in variants:
            observed = driver(directory, text, NAMES)
            require("pinned Clippy", want, locations(observed))
            oracle.append((text, observed))
        clean = []
        for text, observed in oracle:
            clean.append((text, check(root, text, NAMES, observed)))
            check(root, text, NAMES, observed, clippy=True)
        original, edited, _, _ = clean
        edits(root, original, edited)


if __name__ == "__main__":
    main()
