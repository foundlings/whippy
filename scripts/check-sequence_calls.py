"""Compare sequence sizing and repetition controls with Clippy and Whippy."""
from collections import Counter
from pathlib import Path
import tempfile
from rule_controls import check, driver, edits, locations, package, require

NAMES = [
    "clippy::chunks_exact_to_as_chunks",
    "clippy::range_zip_with_len",
    "clippy::manual_slice_size_calculation",
    "clippy::zero_repeat_side_effects",
    "clippy::same_item_push",
    "clippy::manual_repeat_n",
    "clippy::default_instead_of_iter_empty",
]
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::chunks_exact_to_as_chunks, clippy::range_zip_with_len,
clippy::manual_slice_size_calculation, clippy::zero_repeat_side_effects,
clippy::same_item_push, clippy::manual_repeat_n, clippy::default_instead_of_iter_empty)]
fn chunks(bytes: &[u8]) { let _ = bytes.chunks_exact(2); }
fn zipped<T>(slice: &[T]) { for _ in slice.iter().zip(0..slice.len()) {} }
fn size(slice: &[u8]) -> usize { slice.len() * std::mem::size_of::<u8>() }
fn repeat() { let _ = [side_effect(); 0]; }
fn side_effect() -> u8 { 1 }
fn pushes() { let mut v = Vec::new(); for _ in 0..3 { v.push(7); } }
fn repeated() -> Vec<u8> { std::iter::repeat(1).take(3).collect() }
fn empty() -> std::iter::Empty<u8> { std::iter::Empty::default() }
fn quiet<T>(slice: &[T]) { let _ = slice.len(); }
#[allow(clippy::chunks_exact_to_as_chunks)]
fn suppressed_chunks(slice: &[u8]) { let _ = slice.chunks_exact(2); }
#[deny(clippy::manual_repeat_n)]
fn escalated_repeat() { let _ = std::iter::repeat(1).take(3); }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
fn quiet<T>(slice: &[T]) { let _ = slice.len(); }
fn main() {}
'''

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    expected_driver = driver(folder, SOURCE, NAMES)
    expected_names = {site.lint for site in locations(expected_driver)}
    require("explicit positive driver set", set(NAMES), expected_names)
    errors = [site for site in locations(expected_driver) if site.lint == "clippy::manual_repeat_n" and site.level == "error"]
    require("deny escalation", 1, len(errors))
    suppressed_line = SOURCE.splitlines().index("fn suppressed_chunks(slice: &[u8]) { let _ = slice.chunks_exact(2); }") + 1
    if any(site.line == suppressed_line for site in locations(expected_driver)):
        raise ValueError("allow suppression failed")
    clean_driver = driver(folder, CLEAN, NAMES)
    require("quiet driver controls", Counter(), locations(clean_driver))
    original = check(root, SOURCE, NAMES, expected_driver)
    changed = check(root, CLEAN, NAMES, clean_driver)
    edits(root, (SOURCE, original), (CLEAN, changed))
    clippy_original = check(root, SOURCE, NAMES, expected_driver, clippy=True)
    clippy_changed = check(root, CLEAN, NAMES, clean_driver, clippy=True)
    edits(root, (SOURCE, clippy_original), (CLEAN, clippy_changed), clippy=True)
