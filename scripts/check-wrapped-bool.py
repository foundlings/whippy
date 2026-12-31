"""Compare wrapped Boolean guards with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
import sys

from rule_controls import check, driver, locations, package, require

lint = "clippy::needless_bool"
source = """#![allow(dead_code, clippy::needless_return)]
#![warn(clippy::needless_bool)]
fn option(value: bool) -> Option<bool> {
    if value { return Some(false); }
    Some(true)
}
fn result(value: bool) -> Result<bool, ()> {
    if value { return Ok(true); }
    Ok(false)
}
struct Local(bool);
fn local(value: bool) -> Local {
    if value { return Local(false); }
    Local(true)
}
enum Choice { Left(bool), Right(bool) }
fn mismatched(value: bool) -> Choice {
    if value { return Choice::Left(false); }
    Choice::Right(true)
}
fn equal(value: bool) -> Option<bool> {
    if value { return Some(true); }
    Some(true)
}
fn mismatched(value: bool) -> Result<bool, ()> {
    if value { return Err(()); }
    Ok(false)
}
fn make(value: bool) -> bool { value }
fn function(value: bool) -> bool {
    if value { return make(false); }
    make(true)
}
fn prior(value: bool, other: bool) -> Option<bool> {
    if other { return Some(true); }
    if value { return Some(false); }
    Some(true)
}
fn commented(value: bool) -> Option<bool> {
    if value { return Some(false); }
    /* keep this explanation */ Some(true)
}
fn main() {}
"""
with TemporaryDirectory(dir="scratch") as tmp:
    folder = Path(tmp).resolve()
    root = package(folder)
    for level in ("warn", "deny"):
        text = source.replace("#![warn(", f"#![{level}(")
        pinned = driver(folder, text, {lint})
        starts = Counter((site.line, site.column) for site in locations(pinned).elements())
        expected = Counter({(4, 5): 1, (8, 5): 1, (13, 5): 1})
        require("pinned wrapped boolean starts", expected, starts)
        for clippy in (False, True):
            check(root, text, {lint}, pinned if "green" in sys.argv else Counter(), clippy=clippy)
        suppressed = text.replace("#![allow(dead_code, clippy::needless_return)]", "#![allow(dead_code, clippy::needless_return, clippy::needless_bool)]")
        for clippy in (False, True):
            check(root, suppressed, {lint}, Counter(), clippy=clippy)
        print(level, starts, flush=True)
