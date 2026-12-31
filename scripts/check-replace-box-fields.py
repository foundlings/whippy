"""Independent controls for current boxed places and earlier consumed bindings."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

lint = "clippy::replace_box"
source = """#![allow(unused)]
#![warn(clippy::replace_box)]
struct Pair { data: Box<String> }
struct Slot(Box<String>);
fn main() {
    let mut pair = Pair { data: Box::new(String::from("old")) };
    pair.data = Box::new(String::from("new"));
    let mut other = Pair { data: Box::new(String::from("old")) };
    _ = other.data;
    other.data = Box::new(String::from("new"));
    let mut item = Pair { data: Box::new(String::from("old")) };
    let taken = item.data;
    item.data = Box::new(String::from("new"));
    let mut item = Pair { data: Box::new(String::from("next")) };
    item.data = Box::new(String::from("live"));
    let mut slot = Slot(Box::new(String::from("old")));
    _ = slot.0;
    slot.0 = Box::new(String::from("new"));
    let late: Box<String>;
    late = Box::new(String::from("init"));
    let mut value = Box::new(String::from("initial"));
    drop(value);
    value = Box::new(String::from("first assignment"));
    let mut value = Box::new(String::from("shadow"));
    let ref _reference = value;
    value = Box::new(String::from("replacement"));
    let mut final_value = Box::new(String::from("initial"));
    final_value = Box::new(String::from("replacement"));
    final_value;
}
"""
with TemporaryDirectory(dir="scratch") as tmp:
    folder = Path(tmp).resolve()
    root = package(folder)
    for level in ("warn", "deny"):
        text = source.replace("#![warn(", f"#![{level}(")
        pinned = driver(folder, text, {lint})
        starts = Counter((site.line, site.column) for site in locations(pinned).elements())
        require("initialization boundary", Counter({(7, 5): 1, (10, 5): 1, (15, 5): 1, (18, 5): 1, (26, 5): 1}), starts)
        for clippy in (False, True):
            check(root, text, {lint}, pinned, clippy=clippy)
        print(level, starts, flush=True)

    muted = source.replace("#![warn(", "#![allow(")
    changed = source.replace("_ = other.data;", "drop(other.data);")
    changed_pinned = driver(folder, changed, {lint})
    changed_starts = Counter((site.line, site.column) for site in locations(changed_pinned).elements())
    require("consumed field", Counter({(7, 5): 1, (15, 5): 1, (18, 5): 1, (26, 5): 1}), changed_starts)
    require("suppressed lint", Counter(), driver(folder, muted, {lint}))
    for clippy in (False, True):
        check(root, muted, {lint}, Counter(), clippy=clippy)
        original_report = check(root, source, {lint}, driver(folder, source, {lint}), clippy=clippy)
        changed_report = check(root, changed, {lint}, changed_pinned, clippy=clippy)
        edits(root, (source, original_report), (changed, changed_report), clippy=clippy)
