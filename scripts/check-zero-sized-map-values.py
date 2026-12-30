"""Compare zero-sized map value diagnostics with pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import require
from rule_controls import check, driver, edits, locations, package

LINT = "clippy::zero_sized_map_values"
SOURCE = """#![warn(clippy::zero_sized_map_values)]
#![allow(dead_code)]
use std::collections::{BTreeMap, HashMap};

struct Marker;
struct Byte(u8);
type Nested = Option<BTreeMap<u8, Marker>>; // map
type Nonzero = BTreeMap<u8, Byte>;
static STATIC_MARKERS: Option<HashMap<u8, Marker>> = None; // map
static STATIC_BYTES: Option<HashMap<u8, Byte>> = None;
type Alias<K, V> = HashMap<K, V>;
type UnitAlias = Alias<u8, ()>; // map

trait Sample {
    fn map(&self, value: HashMap<u8, Marker>); // map
}

impl Sample for Marker {
    fn map(&self, _: HashMap<u8, Marker>) {}
}

mod custom {
    pub struct HashMap<K, V>(K, V);
}
type Lookalike = custom::HashMap<u8, Marker>;

macro_rules! generated {
    () => { type MacroMap = BTreeMap<u8, Marker>; };
}
generated!();

fn main() {
    let _: HashMap<u8, Marker> = HashMap::new(); // map map
    let _: BTreeMap<_, _> = std::iter::empty::<(i32, ())>().collect(); // map
    let _: BTreeMap<u8, Byte> = BTreeMap::new();
}
"""


def expected_at(reference, source):
    expected = driver(reference, source, {LINT})
    actual = Counter(site.line for site in locations(expected).elements())
    marked = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        _, sep, marker = line.partition("//")
        if sep and marker.strip().split() in (["map"], ["map", "map"]):
            marked[line_number] = len(marker.split())
    require("pinned zero-sized map lines", marked, actual)
    return expected


def main():
    edited = SOURCE.replace("Option<BTreeMap<u8, Marker>>; // map",
                            "Option<BTreeMap<u8, Byte>>;")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        root = package(reference)
        expected = expected_at(reference, SOURCE)
        changed = expected_at(reference, edited)
        original = check(root, SOURCE, {LINT}, expected, messages=True, clippy=True)
        replacement = check(root, edited, {LINT}, changed, messages=True, clippy=True)
        edits(root, (SOURCE, original), (edited, replacement), clippy=True)


if __name__ == "__main__":
    main()
