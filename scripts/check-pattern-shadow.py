"""Compare lexical pattern shadowing and prevent bindings from leaking between arms."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, package, primary_ranges, require

UNRELATED = "clippy::shadow_unrelated"
REUSE = "clippy::shadow_reuse"
NAMES = {UNRELATED, REUSE, "clippy::shadow_same"}
SOURCE = """#![warn(clippy::shadow_unrelated, clippy::shadow_reuse, clippy::shadow_same)]
fn main() {
    let n = 1;
    match Some(2) {
        Some(n) => { let n = 3; }
        None => {}
    }
    if let Some(n) = Some(4) {}
    while let Some(n) = Some(5) { if n == 5 { break; } }
    let _ = |[n]: [u32; 1]| { let n = 6; };
    let prior = Some(1);
    if let Some(prior) = prior {}
    let _ = [0; { let size = 1; if let Some(size) = Some(2) { size } else { 1 } }];
    match Some(3) { Some(fresh) if fresh == 2 => {}, Some(fresh) => {}, _ => {} }
    let initial = if let Some(initial) = Some(4) { initial } else { 0 };
    #[allow(clippy::shadow_unrelated)]
    if let Some(n) = Some(6) {}
}
"""
EDIT = SOURCE.replace("let n = 1;", "let old = 1;")


def compare(folder, root, source, unrelated, compat):
    spans = Counter()
    expected = driver(folder, source, NAMES, primary_ranges=spans)
    require("driver classes", Counter([(UNRELATED, n) for n in unrelated] + [(REUSE, 12)]),
            Counter((site.lint, site.line) for site, _ in expected.elements()))
    report = check(root, source, NAMES, expected, messages=True, clippy=compat)
    require("pattern spans", spans, primary_ranges(report, NAMES))
    return report


with TemporaryDirectory(dir="scratch") as tmp:
    folder = Path(tmp).resolve()
    root = package(folder)
    for compat in (False, True):
        original = compare(folder, root, SOURCE, [5, 5, 8, 9, 10, 10, 13], compat)
        changed = compare(folder, root, EDIT, [5, 10, 13], compat)
        edits(root, (SOURCE, original), (EDIT, changed), clippy=compat)
