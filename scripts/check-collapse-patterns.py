"""Compare nested pattern diagnostics and verify that no edits are invented."""
from collections import Counter
import json
from pathlib import Path
import re
import sys
import tempfile

from clippy_tree import CACHE
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::collapsible_match"
TARGETS = {"ui/collapsible_match.rs": {100, 110, 254, 317, 328, 338, 348},
           "ui/collapsible_match2.rs": {8, 16, 49}}

SOURCE = """#![allow(dead_code, unused_variables, clippy::single_match)]
#[derive(Clone, Copy)]
enum Kind { A(u8), B(u8), Other }
enum Custom { Number(u8), None }
fn run(v: Option<Option<u8>>, flag: bool) {
    match v { Some(x) => match x { Some(n) => drop(n), None => return }, _ => return } // hit
    match v { Some(x) => match x { Some(n) => drop(n), _ => return }, None => return } // hit
    match v { Some(x) if flag => match x { Some(n) => drop(n), _ => return }, _ => return } // hit
    match v { Some(x) => match x { Some(n) => drop(n), _ => return }, _ if flag => return, _ => return } // hit
    match v { Some(x) if x.is_some() => match x { Some(n) => drop(n), _ => return }, _ => return }
    if let Some(x) = v { if let Some(n) = x { println!("x is just text"); } } // hit
    if let Some(x) = v { if let Some(n) = x { println!("{x:?}"); } }
    match Some(Custom::Number(3)) { Some(x) => match x { Custom::Number(n) => drop(n), Custom::None => return }, _ => return }
}
fn refs(v: Option<&[u8; 1]>, owned: Option<Vec<u8>>, raw: Option<*const u8>) {
    match v { Some(x) => match *x { [1] => drop(()), _ => () }, _ => () } // hit
    match owned { Some(x) => match *x { [1] => drop(()), _ => () }, _ => () }
    const NULL: *const u8 = std::ptr::null();
    if let Some(x) = raw { match &raw const *x { NULL => drop(()), _ => () } }
}
fn flag() -> bool { false }
fn alternatives(v: Option<Kind>) {
    #[clippy::msrv = "1.52.0"]
    let _ = match v { Some(x) => match x { Kind::A(x) | Kind::B(x) => x, _ => 0 }, _ => 0 };
    #[clippy::msrv = "1.53.0"]
    let _ = match v { Some(x) => match x { Kind::A(x) | Kind::B(x) => x, _ => 0 }, _ => 0 }; // hit
}
fn main() {}
"""


def pinned(report, level):
    for path, lines in TARGETS.items():
        stderr = (CACHE / path).with_suffix(".stderr").read_text()
        expected = Counter((int(line), int(col), msg, level) for msg, line, col in re.findall(
            rf"^error: (.+)\n +--> tests/{re.escape(path)}:(\d+):(\d+)", stderr, re.M)
            if int(line) in lines)
        if {site[0] for site in expected} != lines:
            raise ValueError(expected)
        rows = [r for r in report["diagnostics"] if r["code"] == LINT and r["path"] == path
                and r["line"] in lines]
        require(path, expected, Counter((r["line"], r["column"], r["message"], r["severity"]) for r in rows))
        if any(r.get("suggestions") for r in rows):
            raise ValueError("unexpected pattern edit")


def verify(folder, root, text):
    fixes = Counter()
    expected = driver(folder, text, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(text.splitlines(), 1) if line.endswith("// hit"))
    require("driver", marked, Counter(site.line for site in locations(expected).elements()))
    require("driver edits", Counter(), fixes)
    report = check(root, text, {LINT}, expected, messages=True, clippy=True)
    if any(r.get("suggestions") for r in report["diagnostics"] if r["code"] == LINT):
        raise ValueError("unexpected edit")
    return text, report


if __name__ == "__main__":
    if len(sys.argv) > 1:
        pinned(json.loads(Path(sys.argv[1]).read_bytes()), sys.argv[2])
    else:
        with tempfile.TemporaryDirectory(dir="scratch") as temp:
            folder = Path(temp).resolve()
            root = package(folder)
            changed = SOURCE.replace('println!("x is just text"); } } // hit', 'println!("{x:?}"); } }')
            edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
