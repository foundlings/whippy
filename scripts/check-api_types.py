"""Check independent controls for the API and written-type lint family."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import check, driver, edits, locations, package, require

NAMES = [
    "clippy::redundant_allocation",
    "clippy::borrow_interior_mutable_const",
    "clippy::declare_interior_mutable_const",
    "clippy::implied_bounds_in_impls",
    "clippy::result_large_err",
    "clippy::mutable_key_type",
    "clippy::result_unit_err",
    "clippy::extra_unused_type_parameters",
]

SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::redundant_allocation, clippy::borrow_interior_mutable_const,
    clippy::declare_interior_mutable_const, clippy::implied_bounds_in_impls,
    clippy::result_large_err, clippy::mutable_key_type, clippy::result_unit_err,
    clippy::extra_unused_type_parameters)]
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::AtomicUsize;
fn nested(_: Box<Box<u8>>) {}
fn plain_box(_: Box<u8>) {}
const SHARED: Cell<u8> = Cell::new(0);
const ATOM: AtomicUsize = AtomicUsize::new(0);
fn borrow() { let _ = &SHARED; }
fn plain() { let _ = &7; }
trait Parent {}
trait Child: Parent {}
fn implied() -> impl Child + Parent { struct Both; impl Parent for Both {} impl Child for Both {} Both }
fn distinct() -> impl Parent { struct Only; impl Parent for Only {} Only }
fn large_error() -> Result<(), [u8; 256]> { Ok(()) }
fn small_error() -> Result<(), u8> { Ok(()) }
fn unknown_error<T>() -> Result<(), T> { loop {} }
fn mutable_key() { let _map: HashMap<Cell<u8>, u8> = HashMap::new(); }
fn stable_key() { let _: HashMap<u8, Cell<u8>> = HashMap::new(); }
pub fn unit_error() -> Result<u8, ()> { Ok(0) }
fn private_unit() -> Result<u8, ()> { Ok(0) }
fn custom_error() -> Result<u8, u8> { Ok(0) }
fn unused<T>(_: u8) { let _ = 0; }
fn used<T>(value: T) -> T { value }
mod shadowed {
    type AtomicUsize = usize;
    const NUMBER: AtomicUsize = 1;
    struct Cell(u8);
    const VALUE: Cell = Cell(0);
    fn plain() { let _ = &VALUE; }
}
mod custom_result {
    struct Result<T, E>(T, E);
    fn quiet() -> Result<u8, ()> { Result(0, ()) }
}
mod custom_box {
    struct Box<T>(T);
    fn quiet(_: Box<Box<u8>>) {}
}
fn main() {}
'''

LEVEL_SOURCE = r'''#![allow(dead_code)]
use std::cell::Cell;
use std::collections::HashMap;
#[allow(clippy::declare_interior_mutable_const)] const ALLOWED_CELL: Cell<u8> = Cell::new(0);
#[deny(clippy::declare_interior_mutable_const)] const DENIED_CELL: Cell<u8> = Cell::new(0);
#[allow(clippy::borrow_interior_mutable_const)] fn quiet_borrow() { let _ = &ALLOWED_CELL; }
#[deny(clippy::borrow_interior_mutable_const)] fn denied_borrow() { let _ = &DENIED_CELL; }
trait Parent {}
trait Child: Parent {}
#[allow(clippy::implied_bounds_in_impls)] fn quiet_bound() -> impl Child + Parent { struct Both; impl Parent for Both {} impl Child for Both {} Both }
#[deny(clippy::implied_bounds_in_impls)] fn denied_bound() -> impl Child + Parent { struct Both; impl Parent for Both {} impl Child for Both {} Both }
#[allow(clippy::redundant_allocation)] fn quiet_alloc(_: Box<Box<u8>>) {}
#[deny(clippy::redundant_allocation)] fn denied_alloc(_: Box<Box<u8>>) {}
#[allow(clippy::result_large_err)] fn quiet_large() -> Result<(), [u8; 256]> { Ok(()) }
#[deny(clippy::result_large_err)] fn denied_large() -> Result<(), [u8; 256]> { Ok(()) }
#[allow(clippy::mutable_key_type)] fn quiet_key() { let _map: HashMap<Cell<u8>, u8> = HashMap::new(); }
#[deny(clippy::mutable_key_type)] fn denied_key() { let _map: HashMap<Cell<u8>, u8> = HashMap::new(); }
#[allow(clippy::result_unit_err)] pub fn quiet_unit() -> Result<u8, ()> { Ok(0) }
#[deny(clippy::result_unit_err)] pub fn denied_unit() -> Result<u8, ()> { Ok(0) }
#[allow(clippy::extra_unused_type_parameters)] fn quiet_unused<T>(_: u8) { let _ = 0; }
#[deny(clippy::extra_unused_type_parameters)] fn denied_unused<T>(_: u8) { let _ = 0; }
fn main() {}
'''


def controls(changed):
    if changed:
        source = SOURCE.replace("fn nested(_: Box<Box<u8>>)", "fn nested(_: Box<u8>)")
        source = source.replace("let _ = &SHARED;", "let _ = SHARED;")
        source = source.replace("const SHARED: Cell<u8> = Cell::new(0);", "const SHARED: u8 = 0;")
        source = source.replace("impl Child + Parent", "impl Child")
        source = source.replace("[u8; 256]", "[u8; 8]")
        source = source.replace("HashMap<Cell<u8>, u8>", "HashMap<u8, u8>")
        source = source.replace("pub fn unit_error() -> Result<u8, ()>", "pub fn unit_error() -> Result<u8, u8>")
        source = source.replace("fn unused<T>(_: u8)", "fn unused(_: u8)")
    else:
        source = SOURCE
    return source


with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    guard_source = r'''#![allow(dead_code)]
#![warn(clippy::declare_interior_mutable_const, clippy::extra_unused_type_parameters)]
use std::{cell::Cell, mem::MaybeUninit};
const EMPTY: MaybeUninit<Cell<u8>> = MaybeUninit::uninit();
trait Slots: Sized {
    const REQUIRED: Cell<Self>;
    const OPTIONAL: Option<Cell<Self>>;
}
fn unused<T, U: Default, V: Default>() where T: Default { unimplemented!() }
trait Records {
    type Wrapper<T>;
    const PROJECTED: Self::Wrapper<Cell<u32>>;
    const DIRECT: Cell<Self::Wrapper<u32>>;
}
fn main() {}
'''
    guard_names = ['clippy::declare_interior_mutable_const', 'clippy::extra_unused_type_parameters']
    companions = Counter()
    guard_driver = driver(folder, guard_source, guard_names,
                          paired_primary=("clippy::extra_unused_type_parameters", companions),
                          companion_count=2)
    require("grouped bound locations", Counter({(9, 14): 1, (9, 26): 1}), companions)
    check(root, guard_source, guard_names, guard_driver)
    states = []
    for changed in (False, True):
        text = controls(changed)
        expected = driver(folder, text, NAMES)
        actual_driver = locations(expected)
        if not changed:
            for name in NAMES:
                expected_count = 2 if name == "clippy::declare_interior_mutable_const" else 1
                require(f"original driver control {name}", expected_count, sum(n for site, n in actual_driver.items() if site.lint == name))
        states.append((text, expected, actual_driver))
    require("remaining atomic declaration", Counter({"clippy::declare_interior_mutable_const": 1}),
            Counter(site.lint for site in states[1][2].elements()))
    levels = driver(folder, LEVEL_SOURCE, NAMES)
    for name in NAMES:
        found = [(site, count) for site, count in locations(levels).items() if site.lint == name]
        require(f"suppression and escalation {name}", 1, sum(count for _, count in found))
        require(f"deny severity {name}", {"error"}, {site.level for site, _ in found})
    for compat in (False, True):
        reports = [check(root, text, NAMES, expected, clippy=compat) for text, expected, _ in states]
        check(root, LEVEL_SOURCE, NAMES, levels, clippy=compat)
        edits(root, (states[0][0], reports[0]), (states[1][0], reports[1]), clippy=compat)
    print("eight original driver controls and full edit reversal matched")
