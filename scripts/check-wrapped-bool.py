"""Check same constructor identity and distinct wrapped boolean outcomes."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

lint = "clippy::needless_bool"
source = """#![allow(dead_code, clippy::needless_return)]
#![warn(clippy::needless_bool)]
fn maybe(open: bool) -> Option<bool> {
    if open { return Some(false); }
    Some(true)
}
fn response(left: u8, right: u8) -> Result<bool, ()> {
    let reserve = right > 2;
    if left < right && reserve { return Ok(true); }
    Ok(false)
}
struct Wrapper(bool);
fn local(open: bool) -> Wrapper {
    if open { return Wrapper(true); }
    Wrapper(false)
}
fn noisy(open: bool) -> bool { println!("checked"); open }
fn impure(open: bool) -> bool {
    if open { return noisy(true); }
    noisy(false)
}
fn equal(open: bool) -> Option<bool> {
    if open { return Some(true); }
    Some(true)
}
fn mismatched(open: bool) -> Result<bool, bool> {
    if open { return Err(true); }
    Ok(false)
}
fn earlier(bound: bool, active: bool) -> Option<bool> {
    if bound { return Some(false); }
    if active { return Some(true); }
    Some(false)
}
fn comment(active: bool) -> Option<bool> {
    if active { return Some(true); }
    // This comment must survive simplification.
    Some(false)
}
fn earlier_variable(bound: bool, active: bool, value: bool) -> Option<bool> {
    if bound { return Some(value); }
    if active { return Some(true); }
    Some(false)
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
        require("wrapped boolean starts", Counter({(4, 5): 1, (9, 5): 1, (14, 5): 1}), starts)
        for clippy in (False, True):
            check(root, text, {lint}, pinned, clippy=clippy)
        print(level, starts, flush=True)

    suppressed = source.replace("#![warn(", "#![allow(", 1)
    muted = driver(folder, suppressed, {lint})
    require("allow", Counter(), locations(muted))
    changed = source.replace("if open { return Some(false); }",
                             "if open { return Some(true); }", 1)
    for clippy in (False, True):
        check(root, suppressed, {lint}, muted, clippy=clippy)
        states = []
        for text in (source, changed, source):
            pinned = driver(folder, text, {lint})
            states.append((text, check(root, text, {lint}, pinned, clippy=clippy)))
        edits(root, *states, clippy=clippy)
print("Wrapped boolean locations, levels and served reversals matched.")
