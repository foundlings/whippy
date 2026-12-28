"""Compare written formatting and assertion calls with the pinned Clippy driver."""

from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

CASES = (
    ('write_literal', 'write!(out, "{{tag}} {item}", item = "moss");', '"moss"',
     'write!(out, "{{tag}} {item:?}", item = "moss");'),
    ('format_in_format_args', 'println!("{{tag}} {0}", format!("count={count}"));', 'println!',
     'println!("{{tag}} {0} {0}", format!("count={count}"));'),
    ('useless_format', 'let _ = format!("{{tag}}");', 'format!',
     'let _ = format!("{{tag}} {count}");'),
    ('useless_concat', 'let _ = concat!(7,);', 'concat!',
     'let _ = concat!(7, " units");'),
    ('unused_format_specs', 'println!("{{tag}} {:6}", format_args!("moss"));', '{:6}',
     'println!("{{tag}} {:?}", format_args!("moss"));'),
    ('unused_format_specs', 'println!("{:#03X}", count);', '{:#03X}',
     'println!("{:#04X}", count);'),
    ('bool_assert_comparison', 'assert_eq!(count > 1, true);', 'assert_eq!',
     'assert_eq!(true, false);'),
    ('assertions_on_constants', 'assert!(READY);', 'assert!',
     'assert!(count > 1);'),
    ('explicit_write', 'writeln!(std::io::stdout(), "moss").unwrap();', 'writeln!',
     'writeln!(std::io::stdout(), "moss").ok();'),
)
NAMES = {"clippy::" + name for name, *_ in CASES}


def controls(changed):
    lines = ['#![allow(unused)]', 'use std::io::Write;', 'const READY: bool = true;']
    sites = Counter()
    for index, (name, positive, anchor, negative) in enumerate(CASES):
        lint = "clippy::" + name
        for level in ("warn", "deny", "allow"):
            lines += [
                f"#[{level}({lint})]",
                f"fn case_{index}_{level}(count: u8, mut out: Vec<u8>) {{",
            ]
            line = "    " + (negative if changed else positive)
            lines.extend([line, "    " + negative, "}"])
            if not changed and level != "allow":
                severity = "warning" if level == "warn" else "error"
                sites[Finding(lint, "main.rs", len(lines) - 2, line.index(anchor) + 1, severity)] += 1
    lines += [
        "fn shadowed() {",
        "    macro_rules! format { ($($t:tt)*) => { String::new() } }",
        '    println!("{}", format!("shadowed"));',
        "    macro_rules! concat { ($($t:tt)*) => { \"\" } }",
        '    let _ = concat!("shadowed");',
        "}",
        "fn main() {}",
    ]
    return "\n".join(lines) + "\n", sites


def main():
    with TemporaryDirectory() as temporary:
        directory = Path(temporary)
        root = package(directory)
        samples = []
        for changed in (False, True):
            text, expected = controls(changed)
            reference = driver(directory, text, NAMES)
            require("pinned driver sites", expected, locations(reference))
            samples.append((text, reference))
        reports = [(text, check(root, text, NAMES, reference)) for text, reference in samples]
        edits(root, *reports)
    print("Eight rules match pinned primary sites and levels through an edit and reversal")


if __name__ == "__main__":
    main()
