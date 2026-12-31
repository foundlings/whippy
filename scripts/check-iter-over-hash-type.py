"""Compare standard hash iteration loops with pinned Clippy and served scans."""
from collections import Counter
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

from edit_observations import compare_served
from rule_controls import BINARY, check, driver, package, require

NAME = "clippy::iter_over_hash_type"
NAMES = {NAME}
SOURCE = """#![allow(unused)]
#![warn(clippy::iter_over_hash_type)]

use std::collections::{BTreeMap, HashMap, HashSet};
type Map = HashMap<u8, u8>;

fn demonstrate(mut map: Map, set: HashSet<u8>, ordered: BTreeMap<u8, u8>) {
    for _ in map.keys() {}
    for entry in &mut map { let _ = entry; }
    for _ in set.iter() {}
    for _ in ordered.keys() {}
    for _ in set.iter().copied() {}
    let _ = map.values().count();
}

fn main() {}
"""
SPANS = Counter({(8, 5, 27): 1, (9, 5, 45): 1, (10, 5, 27): 1})
RENAMED = """#![allow(unused)]
#![warn(clippy::iter_over_hash_type)]
use std::collections::HashMap as UnorderedMap;
type Table<K, V> = UnorderedMap<K, V>;
fn f(map: Table<u8, u8>) { for _ in map.keys() {} }
fn main() {}
"""
EXCLUSIONS = """#![allow(unused, clippy::all)]
#![warn(clippy::iter_over_hash_type)]
use std::collections::{BTreeMap, HashMap, HashSet};
struct Wrapped(HashSet<u8>);
impl IntoIterator for Wrapped {
    type Item = u8;
    type IntoIter = std::collections::hash_set::IntoIter<u8>;
    fn into_iter(self) -> Self::IntoIter { self.0.into_iter() }
}
fn f(map: HashMap<u8, u8>, set: HashSet<u8>, ordered: BTreeMap<u8, u8>) {
    for _ in ordered.keys() {}
    for _ in set.iter().copied() {}
    for _ in Wrapped(set) {}
    let _ = map.values().count();
}
fn main() {}
"""


def pinned_full_spans(folder, source, level):
    path = folder / "main.rs"
    path.write_text(source)
    process = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", folder, path], capture_output=True, text=True, timeout=30,
    )
    actual = Counter()
    for line in process.stderr.splitlines():
        diagnostic = json.loads(line)
        if (diagnostic.get("code") or {}).get("code") == NAME:
            primary, = (span for span in diagnostic["spans"] if span["is_primary"])
            actual[(primary["line_start"], primary["column_start"],
                    primary["column_end"], diagnostic["level"])] += 1
    wanted = Counter()
    if level != "allow":
        severity = "error" if level == "deny" else "warning"
        wanted.update((line, start, end, severity) for (line, start, end), count in SPANS.items()
                      for _ in range(count))
    require(("pinned full spans", level), wanted, actual)


def scan(root, folder, source, clippy, expected_spans):
    reference = driver(folder, source, NAMES)
    report = check(root, source, NAMES, reference, clippy=clippy)
    actual = Counter((diagnostic["code"], span["line"], span["column"], span["end_column"])
                     for diagnostic in report["diagnostics"] if diagnostic["code"] in NAMES
                     for span in diagnostic["primary_spans"])
    wanted = Counter({(NAME, line, start, end): count
                      for (line, start, end), count in expected_spans.items()})
    require("Whippy complete loop spans", wanted, actual)
    return reference, report


def main():
    with TemporaryDirectory(prefix="whippy-hash-iter-", dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for clippy in (False, True):
            for level in ("warn", "deny", "allow"):
                source = SOURCE.replace("#![warn(clippy::iter_over_hash_type)]",
                                        f"#![{level}(clippy::iter_over_hash_type)]", 1)
                spans = SPANS if level != "allow" else Counter()
                scan(root, folder, source, clippy, spans)
                pinned_full_spans(folder, source, level)
            scan(root, folder, EXCLUSIONS, clippy, Counter())
            renamed = driver(folder, RENAMED, NAMES)
            require((clippy, "renamed import and type alias"), 1, len(renamed))
            check(root, RENAMED, NAMES, renamed, clippy=clippy)
            _, report = scan(root, folder, SOURCE, clippy, SPANS)
            changed = SOURCE.replace("for _ in set.iter() {}", "for _ in ordered.keys() {}", 1)
            _, changed_report = scan(root, folder, changed, clippy,
                                                      SPANS - Counter({(10, 5, 27): 1}))
            compare_served(
                BINARY, root, folder / ("cache-clippy" if clippy else "cache-default"),
                root / "main.rs",
                [(SOURCE, report), (changed, changed_report), (SOURCE, report)],
                profile="clippy" if clippy else None,
            )
    print("Original spans, levels, exclusions and served reversal matched.")


if __name__ == "__main__":
    main()
