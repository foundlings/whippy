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
use serde_json::Value;
struct Guard;
async fn pause() {}
async fn guarded() { let _guard = Guard; pause().await; }
fn fields(range: Range<u8>) -> (u8, u8) { (range.start, range.end) }
fn nested() { if true { if true { if true { let _ = 1; } } } }
'''
CLEAN = r'''#![allow(dead_code)]
use std::ops::Range as Span;
use serde_json::Value as JsonValue;
struct Guard;
async fn pause() {}
async fn guarded() { let _guard = Guard; pause().await; }
fn fields(range: Span<u8>) -> (u8, u8) { (range.start, range.end) }
fn nested() { if true { if true { if true { let _ = 1; } } } }
'''

with TemporaryDirectory(dir="scratch") as temporary:
    root = package(Path(temporary).resolve())
    configuration = root / "clippy.toml"
    configuration.write_text(
        'enforced-import-renames = [{ path = "serde_json::Value", rename = "JsonValue" }]\n'
        'disallowed-fields = ["std::ops::Range::start"]\n'
        'await-holding-invalid-types = ["Guard"]\n'
        'excessive-nesting-threshold = 2\n'
    )
    oracle = driver(root, SOURCE, NAMES)
    observed = {site.lint for site in locations(oracle)}
    require("pinned configured positives", NAMES, observed)
    original = check(root, SOURCE, NAMES, oracle)
    edited_oracle = driver(root, CLEAN, NAMES)
    edited = check(root, CLEAN, NAMES, edited_oracle)
    require("configuration-only clean source", Counter(), locations(edited_oracle))
    edits(root, (SOURCE, original), (CLEAN, edited))
