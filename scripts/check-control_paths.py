"""Compare eight written control-flow checks with original Clippy controls."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAMES = [
    "clippy::while_immutable_condition", "clippy::no_effect",
    "clippy::unnecessary_operation", "clippy::needless_late_init",
    "clippy::diverging_sub_expression", "clippy::short_circuit_statement",
    "clippy::while_let_loop", "clippy::redundant_closure_call",
]
SOURCE = r'''#![allow(dead_code, unused_variables, clippy::all)]
#![warn(clippy::no_effect, clippy::unnecessary_operation, clippy::needless_late_init,
    clippy::diverging_sub_expression, clippy::short_circuit_statement,
    clippy::while_immutable_condition, clippy::while_let_loop, clippy::redundant_closure_call)]
fn effect() -> i32 { 1 }
fn boolean() -> bool { true }
struct Pair(i32);
fn loops(mut flag: bool) {
    while flag { break; }
    while flag { flag = false; }
}
fn pure() { 1; effect(); }
fn operation() { Pair(effect()); effect(); }
fn late(flag: bool) { let value; if flag { value = 1; } else { value = 2; } let _ = value; }
fn diverges(flag: bool) { flag || return; }
fn short_circuit() { boolean() && boolean(); }
fn pattern(value: Option<i32>) { loop { if let Some(item) = value { let _ = item; } else { break; } } }
fn closure() { let _value = (|| 1)(); let _other = (|value| value)(2); }
fn main() {}
'''
EDITED = SOURCE.replace("while flag { break; }", "while flag { flag = false; }").replace("1; effect();", "effect();")


def main():
    with TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        references = []
        for text in (SOURCE, EDITED):
            observed = driver(directory, text, NAMES)
            sites = locations(observed)
            if not sites:
                raise ValueError("pinned Clippy found no selected controls")
            report = check(root, text, NAMES, observed)
            references.append((text, report))
        edits(root, *references)
        print("eight rule controls matched the pinned driver through edit and reversal")


if __name__ == "__main__":
    main()
