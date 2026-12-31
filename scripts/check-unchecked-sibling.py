"""Independent same-impl and visibility checks for checked/unchecked siblings."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

lint = "clippy::unnecessary_unwrap_unchecked"
source = """#![allow(dead_code)]
#![warn(clippy::unnecessary_unwrap_unchecked)]
struct Wrapped(u8);
impl Wrapped { unsafe fn unwrap_unchecked(self) -> u8 { self.0 } }
struct Record;
impl Record {
    fn primary(&self, key: u8) -> Option<u8> { Some(key) }
    unsafe fn primary_unchecked(&self, key: u8) -> u8 { unsafe { self.primary(key).unwrap_unchecked() } }
    fn secondary() -> Result<u8, ()> { Ok(7) }
    unsafe fn secondary_unchecked() -> u8 { unsafe { Self::secondary().unwrap_unchecked() } }
    fn visible(&self) -> Option<u8> { Some(7) }
    pub unsafe fn visible_unchecked(&self) -> u8 { 7 }
    fn safe(&self) -> Option<u8> { Some(7) }
    fn safe_unchecked(&self) -> u8 { 7 }
    fn spelling(&self, key: u8) -> Option<u8> { Some(key) }
    unsafe fn spelling_unchecked(&self, different_key: u8) -> u8 { different_key }
    fn abi(&self) -> Option<u8> { Some(7) }
    unsafe extern "C" fn abi_unchecked(&self) -> u8 { 7 }
    fn binding(&self, key: u8) -> Option<u8> { Some(key) }
    unsafe fn binding_unchecked(&self, mut key: u8) -> u8 { key += 1; key }
    fn wrong_output(&self) -> Option<u8> { Some(7) }
    unsafe fn wrong_output_unchecked(&self) -> u16 { 7 }
    fn custom_wrapper(&self) -> Wrapped { Wrapped(7) }
    unsafe fn custom_wrapper_unchecked(&self) -> u8 { 7 }
    fn cross(&self) -> Option<u8> { Some(7) }
}
impl Record {
    unsafe fn cross_unchecked(&self) -> u8 { 7 }
}
fn main() {
    let record = Record;
    unsafe {
        let _ = Record::primary(&record, 3).unwrap_unchecked();
        let _ = record.primary(5).unwrap_unchecked();
        let _ = Record::secondary().unwrap_unchecked();
        let _ = record.visible().unwrap_unchecked();
        let _ = record.safe().unwrap_unchecked();
        let _ = record.spelling(5).unwrap_unchecked();
        let _ = record.cross().unwrap_unchecked();
        let _ = record.abi().unwrap_unchecked();
        let _ = record.binding(5).unwrap_unchecked();
        let _ = record.wrong_output().unwrap_unchecked();
        let _ = record.custom_wrapper().unwrap_unchecked();
    }
}
"""
with TemporaryDirectory(dir="scratch") as tmp:
    folder = Path(tmp).resolve()
    root = package(folder)
    for level in ("warn", "deny"):
        text = source.replace("#![warn(", f"#![{level}(")
        expected = driver(folder, text, {lint})
        actual = Counter((site.line, site.column) for site in locations(expected).elements())
        positives = ("Record::primary(&record", "record.primary(5)", "Record::secondary()")
        starts = Counter((line, 17) for line, content in enumerate(text.splitlines(), 1)
                         if any(marker in content for marker in positives))
        require("pinned unchecked sibling starts", starts, actual)
        for clippy in (False, True):
            check(root, text, {lint}, expected, clippy=clippy)
        print(level, actual, flush=True)

    suppressed = source.replace("#![warn(", "#![allow(")
    suppressed_expected = driver(folder, suppressed, {lint})
    require("allow", Counter(), locations(suppressed_expected))
    changed = source.replace("Record::primary(&record, 3).unwrap_unchecked()",
                             "Record::primary_unchecked(&record, 3)")
    for clippy in (False, True):
        check(root, suppressed, {lint}, suppressed_expected, clippy=clippy)
        states = []
        for text in (source, changed, source):
            pinned = driver(folder, text, {lint})
            states.append((text, check(root, text, {lint}, pinned, clippy=clippy)))
        edits(root, *states, clippy=clippy)
print("Pinned inherent sibling sites and served reversals matched.")
