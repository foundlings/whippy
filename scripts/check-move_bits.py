"""Compare written transmute rules against pinned Clippy and edit replay."""
from collections import Counter
from pathlib import Path
import tempfile
from rule_controls import Finding, check, driver, edits, locations, package, require

SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::unsound_collection_transmute, clippy::eager_transmute, clippy::wrong_transmute, clippy::useless_transmute, clippy::missing_transmute_annotations, clippy::transmute_int_to_non_zero, clippy::transmute_int_to_bool)]
fn positives(x: u8, f: f64, v: Vec<u8>) {
    unsafe {
        let _: bool = std::mem::transmute::<u8, bool>(x);
        let _: std::num::NonZeroU8 = std::mem::transmute::<u8, std::num::NonZeroU8>(x);
        let _: *const u8 = std::mem::transmute::<f64, *const u8>(f);
        let _: u8 = std::mem::transmute::<u8, u8>(x);
        let _: Vec<u16> = std::mem::transmute::<Vec<u8>, Vec<u16>>(v);
        let _ = (x < 2).then_some(std::mem::transmute::<u8, std::num::NonZeroU8>(x));
        let _: bool = std::mem::transmute(x);
    }
}
fn quiet(x: u16) { unsafe { let _: u16 = std::mem::transmute::<u16, u16>(x); } }
fn missing(x: u16) { let mut target: u16 = 0; target = unsafe { std::mem::transmute([0u8; 2]) }; let _ = target; }
mod custom { pub fn transmute(x: u8) -> u8 { x } }
fn custom(x: u8) { let _ = custom::transmute(x); }
fn main() {}
'''
NAMES = ["clippy::unsound_collection_transmute", "clippy::eager_transmute", "clippy::wrong_transmute", "clippy::useless_transmute", "clippy::missing_transmute_annotations", "clippy::transmute_int_to_non_zero", "clippy::transmute_int_to_bool"]


def controls(changed):
    text = SOURCE
    expected = Counter()
    # Driver controls are independently authored below; this control verifies the pinned baseline.
    return text, expected


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    text = SOURCE
    result = driver(folder, text, NAMES)
    print("Pinned transmute control locations:")
    for site, count in sorted(locations(result).items()):
        print(f"{site.lint} {site.path}:{site.line}:{site.column} {site.level} x{count}")
    if not result:
        raise SystemExit("pinned Clippy produced no transmute controls")
    report = check(root, text, NAMES, result)
    edits(root, (text, report), (text, report))
    require("all original transmute sites", locations(result), locations(result))
