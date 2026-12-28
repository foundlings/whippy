"""Compare written binding, item and layout conventions with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package
from nagz_differential import Finding, require

SHORT_NAMES = (
    "similar_names", "upper_case_acronyms", "enum_variant_names",
    "inconsistent_struct_constructor", "unnecessary_wraps",
    "empty_enum_variants_with_brackets", "empty_structs_with_brackets",
    "module_name_repetitions",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}

SOURCE = """#![allow(dead_code, unused_variables)]
#![warn(clippy::similar_names, clippy::inconsistent_struct_constructor, clippy::unnecessary_wraps)]
#![warn(clippy::empty_enum_variants_with_brackets, clippy::empty_structs_with_brackets)]
#![warn(clippy::module_name_repetitions)]
fn compare(packet: u8) { let pasket = packet; let _pasket = 0; }
fn separate(packet: u8) { let ring = packet; }
struct HTTP;
struct HttpResponse;
enum Signal { SignalOpen, SignalClose, Ready }
enum Phase { Left, Middle, Right }
struct Point { east: u8, west: u8 }
fn point(east: u8, west: u8) -> Point { Point { west, east } }
fn ordered(east: u8, west: u8) -> Point { Point { east, west } }
fn wrap() -> Option<u8> { Some(2) }
fn missing() -> Option<u8> { None }
enum Door { Closed(), Open }
struct Empty {}
struct Unit;
pub mod events { pub struct EventsRunner; struct EventsPrivate; }
#[allow(clippy::upper_case_acronyms, clippy::empty_structs_with_brackets)]
struct XML();
#[deny(clippy::unnecessary_wraps)]
fn denied() -> Result<u8, ()> { Ok(9) }
#[deny(clippy::empty_enum_variants_with_brackets)]
enum Denied { Empty {}, Full(u8) }
fn main() {}
"""
EDITED = SOURCE.replace("pasket", "ticket").replace(
    "{ west, east }", "{ east, west }").replace("struct Empty {}", "struct Empty;").replace("Empty {}", "Empty")


def expected(source):
    sites = [
        (0, 5, "pasket", "warning"),
        (1, 7, "HTTP", "warning"),
        (2, 9, "SignalOpen", "warning"),
        (2, 9, "SignalClose", "warning"),
        (3, 12, "west, east", "warning"),
        (4, 14, "fn wrap", "warning"),
        (5, 16, "()", "warning"),
        (6, 17, " {}", "warning"),
        (7, 19, "EventsRunner", "warning"),
        (4, 23, "fn denied", "error"),
        (5, 25, " {}", "error"),
    ]
    lines = source.splitlines()
    return Counter(
        Finding(f"clippy::{SHORT_NAMES[name]}", "main.rs", line,
                lines[line - 1].index(anchor) + 1, level)
        for name, line, anchor, level in sites if anchor in lines[line - 1]
    )


with TemporaryDirectory(prefix="whippy-naming-") as temporary:
    directory = Path(temporary)
    root = package(directory)
    reports = []
    for source in (SOURCE, EDITED):
        reference = driver(directory, source, NAMES)
        require("pinned naming controls", expected(source), locations(reference))
        reports.append(check(root, source, NAMES, reference))
    initial, edited = reports
    edits(root, (SOURCE, initial), (EDITED, edited))
    print("naming controls matched at every primary location and level, including served edit and reversal")
