"""Compare written literal-zero vec repeats with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

lint = "clippy::zero_repeat_side_effects"
source = """#![allow(unused)]
#![warn(clippy::zero_repeat_side_effects)]
fn observe() -> u16 { println!("read"); 37 }
const EMPTY: usize = 0;
fn main() {
    let created = vec![observe(); 0];
    let assigned;
    assigned = vec![observe(); 0];
    drop(vec![observe(); 0]);
    vec![observe(); 0];
    let _ = vec![observe(); 1];
    let _ = vec![observe(); EMPTY];
    let _ = vec![1_u16; 0];
    let paren = (vec![observe(); 0usize]);
    let hex;
    hex = ((vec![observe(); 0x0]));
    let isolated = { vec![observe(); 0] };
    let _ = vec![observe(); 0 + 0];
    let _ = std::vec![observe(); 0];
    use std::vec as repeat;
    let _ = repeat![observe(); 0];
    macro_rules! vec { ($value:expr; $count:expr) => {{ let _ = $value; $count }} }
    let _ = vec![observe(); 0];
}
"""
with TemporaryDirectory(dir="scratch") as tmp:
    folder = Path(tmp).resolve()
    root = package(folder)
    for level in ("warn", "deny"):
        text = source.replace("#![warn(", f"#![{level}(")
        pinned = driver(folder, text, {lint})
        starts = Counter((site.line, site.column) for site in locations(pinned).elements())
        require("zero repeat starts", Counter({(6, 5): 1, (8, 5): 1, (9, 10): 1, (10, 5): 1, (14, 5): 1, (16, 5): 1, (17, 22): 1}), starts)
        for clippy in (False, True):
            check(root, text, {lint}, pinned, clippy=clippy)
        print(level, starts, flush=True)

    suppressed = source.replace("#![warn(", "#![allow(", 1)
    muted = driver(folder, suppressed, {lint})
    require("allow", Counter(), locations(muted))
    changed = source.replace("assigned = vec![observe(); 0];", "assigned = vec![observe(); 2];", 1)
    for clippy in (False, True):
        check(root, suppressed, {lint}, muted, clippy=clippy)
        states = []
        for text in (source, changed, source):
            pinned = driver(folder, text, {lint})
            states.append((text, check(root, text, {lint}, pinned, clippy=clippy)))
        edits(root, *states, clippy=clippy)
print("Zero-repeat vec starts and served reversals matched.")
