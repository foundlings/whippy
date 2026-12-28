"""Compare written match and pattern diagnostics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

NAMES = '''redundant_at_rest_pattern unneeded_field_pattern unneeded_struct_pattern
match_ref_pats match_single_binding infallible_destructuring_match match_bool'''.split()
LINTS = {"clippy::" + name for name in NAMES}
SOURCE = """#![allow(dead_code, unused_variables, unused_mut, irrefutable_let_patterns)]
#![warn(clippy::unneeded_field_pattern, clippy::match_bool)]
enum Shade { Dark, Light, Empty {} }
struct Unit;
struct Entry { first: bool, second: u8, third: u8 }
struct Wrap(u8);
enum Sole { Wrapped(u8) }
fn side() {}
fn rests(input: &[u8]) {
    let [rest @ ..] = input;
    let [ref mut rest @ ..] = [1u8, 2];
    if let [first, rest @ ..] = input {}
    #[allow(clippy::redundant_at_rest_pattern)]
    let [entire @ ..] = input;
}
fn fields(e: Entry, flag: bool) {
    match e { Entry { first: _, second: 1, third: _ } if flag => (), _ => () }
    match e { Entry { first: _, second: _, third: _ } => () }
    match e { Entry { first: true, .. } => (), _ => () }
    #[allow(clippy::unneeded_field_pattern)]
    match e { Entry { first: _, .. } => () }
}
fn units(shade: Shade, unit: Unit) {
    match shade { Shade::Dark { .. } | Shade::Light {} if true => (), _ => () }
    if let Shade::Empty {} = shade {}
    let Unit {} = unit;
    #[allow(clippy::unneeded_struct_pattern)]
    if let Shade::Light {} = shade {}
}
fn refs(x: &Option<u8>, guard: bool) {
    match x { &Some(7) if guard => (), &None => (), _ => () }
    match &true { &true => (), &false => () }
    match x { &Some(7) => (), _ => () }
    match x { &Some(7) => (), other => () }
    #[allow(clippy::match_ref_pats)]
    match x { &Some(_) => (), &None => () }
}
fn single(pair: (u8, u8), mut byte: u8) {
    match pair { (mut a, ref b) => { a += *b; } }
    match byte { ref mut n => *n += 1 }
    match side() { _ => () }
    match byte { n if n > 0 => (), _ => () }
    #[allow(clippy::match_single_binding)]
    match byte { n => {} }
}
fn destructure(w: Wrap, e: Sole, t: (u8,)) {
    let out = match w { Wrap(ref x) => x };
    let out = match e { Sole::Wrapped(mut x) => x };
    let out = match t { (x,) => x };
    let out = match w { Wrap(x) => x + 1 };
    #[allow(clippy::infallible_destructuring_match, clippy::match_single_binding)]
    let out = match w { Wrap(x) => x };
}
#[deny(clippy::match_bool)]
fn bools(flag: bool, gate: bool, borrowed: &bool) {
    match !flag { true => (), false => () }
    match flag { true if gate => (), _ => () }
    match borrowed { true => (), false => () }
    match flag { true => (), binding => () }
    match flag { true if gate => (), true => (), false => () }
    #[allow(clippy::match_bool)]
    match flag { true => (), false => () }
}
fn main() {}
"""
CHANGED = SOURCE.replace("let [rest @ ..] = input;", "let rest = input;").replace(
    "match !flag { true => (), false => () }", "if !flag {}")


SITES = {
    0: [(10, 9), (11, 9)],
    1: [(17, 23), (17, 44), (18, 15)],
    2: [(24, 30), (24, 52)],
    3: [(31, 5), (32, 5)],
    4: [(18, 5), (21, 5), (39, 5), (40, 5), (41, 5), (49, 5)],
    5: [(47, 5), (48, 5)],
    6: [(56, 5), (57, 5)],
}


def verify(directory):
    root = package(directory)
    expected = driver(directory, SOURCE, LINTS)
    pinned = Counter(Finding("clippy::" + NAMES[index], "main.rs", line, column,
                             "error" if index == 6 else "warning")
                     for index, sites in SITES.items() for line, column in sites)
    require("driver pattern controls", pinned, locations(expected))
    changed = driver(directory, CHANGED, LINTS)
    del pinned[Finding("clippy::redundant_at_rest_pattern", "main.rs", 10, 9, "warning")]
    del pinned[Finding("clippy::match_bool", "main.rs", 56, 5, "error")]
    require("edited driver pattern controls", pinned, locations(changed))
    check(root, SOURCE, LINTS, expected, clippy=True)
    check(root, CHANGED, LINTS, changed, clippy=True)
    cold = check(root, SOURCE, LINTS, expected)
    fresh = check(root, CHANGED, LINTS, changed)
    edits(root, (SOURCE, cold), (CHANGED, fresh))
    print(f"{len(NAMES)} pattern rules, {locations(expected).total()} original findings, "
          f"{locations(changed).total()} edited findings, complete served reversal")


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as folder:
        verify(Path(folder).resolve())
