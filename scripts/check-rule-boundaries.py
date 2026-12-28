"""Cross-check block comments, documentation fences, extrema and vector uses."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = r"""#![allow(dead_code, unused_comparisons, deprecated)]
#![warn(clippy::if_same_then_else, clippy::useless_vec, clippy::absurd_extreme_comparisons, clippy::doc_markdown)]

fn branches(flag: bool) -> i32 {
    if flag { /* north */ 1 } else { /* south */ 1 }
}
fn trailing(flag: bool) -> i32 {
    if flag { 42 /* one */ } else { 42 /* two */ }
}
fn equivalent(flag: bool) -> i32 {
    if flag { /* same */ 1 } else { /* same */ 1 }
}
fn empty(x: bool, y: bool) {
    if x { /* one */ } else if y { }
}
fn extremes(u: u32, v: u8) {
    let _ = u >= u32::max_value();
    let _ = u >= u32::MAX;
    let _ = v < u8::min_value();
    let _ = v < u8::MIN;
}
fn vectors() {
    let _ = vec![1][0];
    let _ = vec![1,2][0];
    let _ = Some(1).map_or(false, |n| n == vec![1][0]);
    let _ = vec![5].len();
    for _n in vec![3,4,5] {}
}
#[cfg_attr(any(), doc = " ```")]
#[cfg_attr(not(any()), doc = " ```ignore")]
/// fn main() {
///     println!("cool");
/// }
/// ```
fn fenced() {}
/// - ```rust
///   /// `inside`
///   pub struct Inner;
///   ```
fn list() {}
/// Avoid file_names in prose.
fn prose() {}
fn local() {
    let xs = vec![1,2];
    let _ = xs[0];
}
fn between(x: bool) {
    if x { local(); /* a */ local(); } else { local(); /* b */ local(); }
}
fn interior(x: bool) -> i32 {
    if x { 1 /* a */ + 2 } else { 1 /* b */ + 2 }
}
/// 1. ```rust
///    // identifiers_in_examples
///    let x = 2;
///    ```
fn ordered() {}
fn declared(flag: bool) -> i32 {
    if flag {
        // one branch
        const ITEM: i32 = 1;
        ITEM
    } else {
        const ITEM: i32 = 1;
        ITEM
    }
}
fn plain(flag: bool) -> i32 {
    if flag {
        const ITEM: i32 = 1;
        ITEM
    } else {
        const ITEM: i32 = 1;
        ITEM
    }
}
fn main() {}
"""
NAMES = ["clippy::if_same_then_else", "clippy::absurd_extreme_comparisons", "clippy::useless_vec", "clippy::doc_markdown"]
BRANCH, BOUND, VECTOR, DOC = NAMES


def controls(changed):
    text = SOURCE
    if changed:
        text = (text.replace("/* south */", "/* north */")
                    .replace("u32::max_value()", "u32::MAX")
                    .replace("file_names", "`file_names`")
                    .replace("for _n in vec![3,4,5]", "for _n in [3,4,5]"))
    sites = [(BRANCH, 8, 13), (BRANCH, 11, 13), (BRANCH, 51, 10), (BRANCH, 69, 13),
             (BOUND, 18, 13), (BOUND, 20, 13), (VECTOR, 44, 14)]
    if changed:
        sites.extend([(BRANCH, 5, 13), (BOUND, 17, 13)])
    else:
        sites.extend([(DOC, 41, 11), (VECTOR, 27, 15)])
    return text, Counter(Finding(code, "main.rs", line, column, "warning")
                         for code, line, column in sites)


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    references = []
    for changed in (False, True):
        text, expected = controls(changed)
        result = driver(folder, text, NAMES)
        require("driver guards", expected, locations(result))
        references.append((text, result))
    scans = [(text, check(root, text, NAMES, result)) for text, result in references]
    edits(root, *scans)
    print("four rule boundaries matched nine driver sites before and after the edit and reversal")
