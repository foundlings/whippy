#!/usr/bin/env python3
"""Compare written output macros with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

NAMES = {
    "print_stdout", "print_stderr", "println_empty_string", "writeln_empty_string",
    "print_with_newline", "write_with_newline", "print_literal",
}
CODES = {f"clippy::{name}" for name in NAMES}

SOURCE = r'''
#![warn(clippy::print_stdout, clippy::print_stderr)]
#![deny(clippy::println_empty_string)]
use std::fmt::Write;

fn main() {
    let mut out = String::new();
    let value = "runtime";
    print!("status"); // print_stdout
    eprintln!("status"); // print_stderr
    println!(""); // print_stdout println_empty_string:error
    eprintln!(r#" "#); // print_stderr
    writeln!(out, r#" "#).ok();
    writeln!(out, r#""#,).ok(); // writeln_empty_string
    writeln!(out).ok();
    print!("one\n"); // print_stdout print_with_newline
    eprint!( // print_stderr print_with_newline
        r"actual
");
    print!(r"escaped\n"); // print_stdout
    print!("escaped\\n"); // print_stdout
    print!("two\n\n"); // print_stdout
    print!("carriage\rreturn\n"); // print_stdout
    write!(&mut out, "one\n").ok(); // write_with_newline
    write!(out, "middle\n{}", value).ok();
    println!("{{}} {} {named}", "fold", named = 'x'); // print_stdout print_literal@fold
    println!("{named}", named = 'x'); // print_stdout print_literal@char
    println!("{0} {0}", "repeated"); // print_stdout
    println!("{:>8} {:?}", "wide", "debug"); // print_stdout
    println!("{}", value); // print_stdout
    println!("{}", 123); // print_stdout
    println!("{}", stringify!(expanded)); // print_stdout
    write!(out, "{}", "write only").ok();

    #[allow(clippy::print_stdout, clippy::print_stderr, clippy::println_empty_string,
            clippy::writeln_empty_string, clippy::print_with_newline, clippy::write_with_newline,
            clippy::print_literal)]
    {
        std::println!("");
        std::eprintln!("");
        writeln!(out, "").ok();
        print!("quiet\n");
        eprint!("quiet\n");
        write!(out, "quiet\n").ok();
        println!("{}", "quiet");
    }

    macro_rules! print { ($($t:tt)*) => { () }; }
    macro_rules! println { ($($t:tt)*) => { () }; }
    macro_rules! eprint { ($($t:tt)*) => { () }; }
    macro_rules! eprintln { ($($t:tt)*) => { () }; }
    macro_rules! write { ($($t:tt)*) => { () }; }
    macro_rules! writeln { ($($t:tt)*) => { () }; }
    print!("shadow\n");
    println!("");
    println!("{}", "shadow");
    eprint!("shadow\n");
    eprintln!("");
    write!(out, "shadow\n");
    writeln!(out, "");
    use std::println as output;
    output!(""); // print_stdout println_empty_string:error
}
'''

POSITIONS = {"fold": '"fold"', "char": "'x'"}


def expected(source):
    counts = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        label = line.partition("// ")[2]
        for mark in label.split():
            name, _, position = mark.partition("@")
            name, _, level = name.partition(":")
            column = line.index(POSITIONS[position]) if position else len(line) - len(line.lstrip())
            counts[Finding(f"clippy::{name}", "main.rs", line_number, column + 1,
                           level or "warning")] += 1
    return counts


def main():
    changed = SOURCE.replace('println!(""); // print_stdout println_empty_string:error',
                             'println!("changed"); // print_stdout', 1)
    changed = changed.replace('write!(&mut out, "one\\n").ok(); // write_with_newline',
                              'write!(&mut out, "one").ok();', 1)
    changed = changed.replace('output!(""); // print_stdout println_empty_string:error',
                              'output!("{}", "fold"); // print_stdout print_literal@fold', 1)
    with TemporaryDirectory() as temporary:
        root = package(Path(temporary))
        observed = driver(root, SOURCE, CODES)
        updated = driver(root, changed, CODES)
        require("original driver locations and levels", expected(SOURCE), locations(observed))
        require("edited driver locations and levels", expected(changed), locations(updated))
        clean = check(root, SOURCE, CODES, observed)
        edited = check(root, changed, CODES, updated)
        edits(root, (SOURCE, clean), (changed, edited))
    print("output macro controls match the pinned driver and served reversal")


if __name__ == "__main__":
    main()
