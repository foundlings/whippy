"""Compare normalization of written literal spellings with the pinned driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

NFC = "clippy::unicode_not_nfc"
NON_ASCII = "clippy::non_ascii_literal"
NAMES = {NFC, NON_ASCII}
SOURCE = """#![allow(dead_code)]
#![warn(clippy::unicode_not_nfc)]
fn ordinary() {
    let _ = '\u212a';
    let _ = "e\u0301";
    let _ = "é";
    let _ = "\\u{212a}";
    let _ = "ASCII";
    let _ = r"u\u0308";
}
#[deny(clippy::unicode_not_nfc)]
fn formatted() {
    print!("a\u030a");
}
#[allow(clippy::unicode_not_nfc)]
fn suppressed() { let _ = '\u212a'; }
#[warn(clippy::non_ascii_literal)]
fn competing() {
    let _ = "o\u0308";
}
fn main() {}
"""
EDITED = (SOURCE.replace("'\u212a'", "'K'").replace("e\u0301", "é")
          .replace("u\u0308", "ü").replace("a\u030a", "å"))
NORMAL = Counter({
    Finding(NFC, "main.rs", 4, 13, "warning"): 1,
    Finding(NFC, "main.rs", 5, 13, "warning"): 1,
    Finding(NFC, "main.rs", 9, 13, "warning"): 1,
    Finding(NFC, "main.rs", 13, 12, "error"): 1,
})
COMPETING = Counter({Finding(NON_ASCII, "main.rs", 19, 13, "warning"): 1})

with TemporaryDirectory(prefix="whippy-nfc-") as directory:
    reference = Path(directory)
    root = package(reference)
    initial = driver(reference, SOURCE, NAMES)
    changed = driver(reference, EDITED, NAMES)
    require("spelling and precedence", NORMAL + COMPETING, locations(initial))
    require("normalized edit", COMPETING, locations(changed))
    for compat in (False, True):
        first = check(root, SOURCE, NAMES, initial, messages=True, clippy=compat)
        second = check(root, EDITED, NAMES, changed, messages=True, clippy=compat)
        edits(root, (SOURCE, first), (EDITED, second), clippy=compat)
    print("NFC spelling, ASCII escape, suppression, competing level and reversal agree.")
