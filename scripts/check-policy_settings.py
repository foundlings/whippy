"""Compare configured policy checks and configuration-only served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAMES = {
    "clippy::missing_enforced_import_renames",
    "clippy::disallowed_fields",
    "clippy::await_holding_invalid_type",
    "clippy::excessive_nesting",
}
SOURCE = r'''#![allow(dead_code)]
use std::ops::Range;
use std::string::String;
struct Guard;
async fn pause() {}
async fn guarded() { let guard = Guard; pause().await; let _ = &guard; }
async fn dropped() { let guard = Guard; drop(guard); pause().await; }
fn fields(range: Range<u8>) -> (u8, u8) { (range.start, range.end) }
fn nested() { if true { if true { if true { let _ = 1; } } } }
'''
CLEAN = r'''#![allow(dead_code)]
use std::ops::Range as Span;
use std::string::String as Text;
struct Guard;
async fn pause() {}
async fn guarded() { let guard = Guard; pause().await; let _ = &guard; }
async fn dropped() { let guard = Guard; drop(guard); pause().await; }
fn fields(range: Span<u8>) -> (u8, u8) { (range.start, range.end) }
fn nested() { if true { if true { if true { let _ = 1; } } } }
'''

with TemporaryDirectory(dir="scratch") as temporary:
    root = package(Path(temporary).resolve())
    configuration = root / "clippy.toml"
    configuration.write_text(
        'enforced-import-renames = [{ path = "std::string::String", rename = "Text" }]\n'
        'disallowed-fields = ["std::ops::Range::start"]\n'
        'await-holding-invalid-types = ["Guard"]\n'
        'excessive-nesting-threshold = 2\n'
    )
    oracle = driver(root, SOURCE, NAMES)
    observed = {site.lint for site in locations(oracle)}
    require("pinned configured positives", NAMES, observed)
    original = check(root, SOURCE, NAMES, oracle)
    original_clippy = check(root, SOURCE, NAMES, oracle, clippy=True)
    configuration.write_text(
        'enforced-import-renames = [{ path = "std::string::String", rename = "Text" }]\n'
        'disallowed-fields = ["std::ops::Range::end"]\n'
        'await-holding-invalid-types = ["AbsentGuard"]\n'
        'excessive-nesting-threshold = 4\n'
    )
    edited_oracle = driver(root, CLEAN, NAMES)
    edited = check(root, CLEAN, NAMES, edited_oracle)
    edited_clippy = check(root, CLEAN, NAMES, edited_oracle, clippy=True)
    require("configuration-only clean source", Counter(), locations(edited_oracle))
    edits(root, (SOURCE, original), (CLEAN, edited))
    edits(root, (SOURCE, original_clippy), (CLEAN, edited_clippy), clippy=True)
