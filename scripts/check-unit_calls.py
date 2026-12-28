"""Compare unit diagnostics with the pinned Clippy driver and served edits."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

SOURCE = r'''#![allow(dead_code)]
use std::hash::{Hash, Hasher};
fn effect() {}
fn unit_cmp() { let _ = effect() == effect(); }
fn unit_arg() { takes({ effect(); }); }
fn takes(_: ()) {}
fn takes_value(_: u8) {}
fn unit_hash() {
    let mut state = std::collections::hash_map::DefaultHasher::new();
    ().hash(&mut state);
    "text".hash(&mut state);
    #[allow(clippy::unit_arg)]
    effect().hash(&mut state);
}
fn maps(value: Option<u8>, result: Result<u8, ()>) {
    value.map(|_| effect());
    result.map(|_| effect());
}
fn collect(values: [u8; 2]) -> Result<(), ()> {
    values.into_iter().map(|_| Ok::<(), ()>(())).collect()
}
fn collect_nonunit(values: [u8; 2]) -> Result<Vec<()>, ()> {
    values.into_iter().map(|_| Ok::<(), ()>(())).collect()
}
fn local() { let value = effect(); let _ = value; let number = 1; let _ = number; }
fn ord(values: &mut [u8]) { values.sort_by_key(|_| { effect(); }); values.sort_by_key(|value| *value); }
fn nonunit_argument() { takes_value({ 1 }); }
fn quiet(value: u8) { let _ = value == 1; let _ = Some(value).map(|n| n + 1); }
#[allow(clippy::unit_cmp, clippy::unit_arg, clippy::unit_hash, clippy::unit_return_expecting_ord,
        clippy::option_map_unit_fn, clippy::result_map_unit_fn,
        clippy::map_collect_result_unit, clippy::let_unit_value)]
fn allowed(value: Option<u8>, result: Result<u8, ()>, values: &mut [u8]) {
    let _ = effect() == effect();
    takes({ effect(); });
    let mut state = std::collections::hash_map::DefaultHasher::new();
    ().hash(&mut state);
    value.map(|_| effect());
    result.map(|_| effect());
    let collected: Result<(), ()> = [1, 2].into_iter().map(|_| Ok::<(), ()>(())).collect();
    let _ = collected;
    let unit = effect();
    let _ = unit;
    values.sort_by_key(|_| { effect(); });
}
#[deny(clippy::unit_cmp, clippy::unit_hash, clippy::unit_return_expecting_ord,
       clippy::unit_arg, clippy::let_unit_value, clippy::option_map_unit_fn,
       clippy::result_map_unit_fn, clippy::map_collect_result_unit)]
fn denied(value: Option<u8>, result: Result<u8, ()>, values: &mut [u8]) {
    let _ = effect() == effect();
    takes({ effect(); });
    let mut state = std::collections::hash_map::DefaultHasher::new();
    ().hash(&mut state);
    value.map(|_| effect());
    result.map(|_| effect());
    let collected: Result<(), ()> = [1, 2].into_iter().map(|_| Ok::<(), ()>(())).collect();
    let _ = collected;
    let unit = effect();
    let _ = unit;
    values.sort_by_key(|_| { effect(); });
}
fn main() {}
'''
NAMES = [
    "clippy::unit_cmp", "clippy::unit_hash", "clippy::unit_return_expecting_ord",
    "clippy::unit_arg", "clippy::let_unit_value", "clippy::option_map_unit_fn",
    "clippy::result_map_unit_fn", "clippy::map_collect_result_unit",
]

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    context_source = r'''#![allow(dead_code, unused_must_use)]
#![warn(clippy::let_unit_value, clippy::option_map_unit_fn)]
async fn direct() {
    let _ = async { let _value = 3; }.await;
}
fn dispatch(slot: Option<&mut usize>) {
    slot.map(|value| { *value += 1; }).unwrap_or_else(|| { println!("empty"); });
}
fn main() {}
'''
    context_names = ['clippy::let_unit_value', 'clippy::option_map_unit_fn']
    context_driver = driver(folder, context_source, context_names)
    check(root, context_source, context_names, context_driver)
    expected = driver(folder, SOURCE, NAMES)
    actual = locations(expected)
    present = {site.lint for site in actual}
    require("every unit lint has an original positive", set(NAMES), present)
    if len(actual) < len(NAMES):
        raise ValueError(("control multiplicity", actual))
    clean = check(root, SOURCE, NAMES, expected)
    changed_source = SOURCE.replace("effect() == effect()", "1 == 2")
    changed_driver = driver(folder, changed_source, NAMES)
    changed = check(root, changed_source, NAMES, changed_driver)
    edits(root, (SOURCE, clean), (changed_source, changed))
    print("unit controls matched the pinned driver and served edit reversal")
