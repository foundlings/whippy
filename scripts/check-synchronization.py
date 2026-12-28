"""Compare direct synchronization diagnostics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import json
import os
import subprocess
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SHORT_NAMES = (
    "if_let_mutex",
    "let_underscore_lock",
    "await_holding_lock",
    "await_holding_refcell_ref",
    "arc_with_non_send_sync",
    "readonly_write_lock",
    "mut_mutex_lock",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''#![allow(dead_code, unused_variables, unused_mut)]
#![allow(let_underscore_lock)]
#![warn(clippy::if_let_mutex, clippy::let_underscore_lock, clippy::await_holding_lock,
    clippy::await_holding_refcell_ref, clippy::arc_with_non_send_sync,
    clippy::readonly_write_lock, clippy::mut_mutex_lock)]
use std::cell::RefCell;
use std::sync::{Arc, Mutex, RwLock};

async fn wait() {}
fn if_let_lock(mutex: &Mutex<Result<u8, ()>>) {
    if let Ok(value) = mutex.lock() { let _ = value; } else { let _ = mutex.lock(); }
}
async fn lock_await(mutex: &Mutex<()>) {
    let guard = mutex.lock().unwrap();
    wait().await;
    drop(guard);
}
async fn cell_await(cell: &RefCell<u8>) {
    let guard = cell.borrow();
    wait().await;
    drop(guard);
}
fn shared_cell() { let _ = Arc::new(RefCell::new(1)); }
fn read_only(lock: &RwLock<u8>) { let guard = lock.write().unwrap(); let _ = *guard; }
fn mutable_lock(lock: &mut Mutex<u8>) { let guard = lock.lock().unwrap(); drop(guard); }

mod unrelated {
    pub struct Mutex;
    impl Mutex { pub fn lock(&self) {} }
    pub fn quiet(value: &Mutex) { value.lock(); }
}
fn distinct_locks(left: &Mutex<()>, right: &Mutex<()>) {
    if let Ok(_guard) = left.lock() { } else { let _ = right.lock(); }
}
async fn scoped(cell: &RefCell<u8>, lock: &Mutex<()>) {
    { let _guard = cell.borrow(); }
    { let _guard = lock.lock().unwrap(); }
    wait().await;
}
fn send_sync() { let _ = Arc::new(1_u8); }
fn actual_mutation(lock: &RwLock<u8>) { let mut guard = lock.write().unwrap(); *guard += 1; }
fn owned_mutex() { let lock = Mutex::new(1); let _guard = lock.lock().unwrap(); }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code, unused_variables, unused_mut)]
#![allow(let_underscore_lock)]
#![warn(clippy::if_let_mutex, clippy::let_underscore_lock, clippy::await_holding_lock,
    clippy::await_holding_refcell_ref, clippy::arc_with_non_send_sync,
    clippy::readonly_write_lock, clippy::mut_mutex_lock)]
use std::cell::RefCell;
use std::sync::{Arc, Mutex, RwLock};
async fn wait() {}
mod unrelated { pub struct Mutex; impl Mutex { pub fn lock(&self) {} } pub fn quiet(value: &Mutex) { value.lock(); } }
fn distinct_locks(left: &Mutex<()>, right: &Mutex<()>) { if let Ok(_guard) = left.lock() { } else { let _ = right.lock(); } }
async fn scoped(cell: &RefCell<u8>, lock: &Mutex<()>) { { let _guard = cell.borrow(); } { let _guard = lock.lock().unwrap(); } wait().await; }
fn send_sync() { let _ = Arc::new(1_u8); }
fn actual_mutation(lock: &RwLock<u8>) { let mut guard = lock.write().unwrap(); *guard += 1; }
fn owned_mutex() { let lock = Mutex::new(1); let _guard = lock.lock().unwrap(); }
fn main() {}
'''
PARKING_SOURCE = r'''#![allow(dead_code, unused_variables, let_underscore_lock)]
#![warn(clippy::let_underscore_lock)]
use parking_lot::{Mutex, RwLock};
fn discarded() {
    let mutex = Mutex::new(());
    let _ = mutex.lock();
    let lock = RwLock::new(0_u8);
    let _ = lock.read();
    let _ = lock.write();
}
mod unrelated {
    pub struct Mutex;
    impl Mutex { pub fn lock(&self) {} }
    pub fn quiet(lock: &Mutex) { let _ = lock.lock(); }
}
fn named_and_values() {
    let mutex = Mutex::new(());
    let _guard = mutex.lock();
    let _ = mutex;
}
fn main() {}
'''
PARKING_CLEAN = r'''#![allow(dead_code, unused_variables, let_underscore_lock)]
#![warn(clippy::let_underscore_lock)]
use parking_lot::{Mutex, RwLock};
mod unrelated { pub struct Mutex; impl Mutex { pub fn lock(&self) {} } pub fn quiet(lock: &Mutex) { let _ = lock.lock(); } }
fn named_and_values() { let mutex = Mutex::new(()); let _guard = mutex.lock(); let _ = mutex; }
fn main() {}
'''


def old_edition_driver(root, source, names, expected_names=None, edition=2021):
    """Run the pinned driver at a selected edition for if_let_mutex's edition gate."""
    path = root / "main.rs"
    output = root.parent / "edition-driver-output"
    output.mkdir(exist_ok=True)
    path.write_text(source)
    process = subprocess.run(
        ["clippy-driver", f"--edition={edition}", "--emit=metadata", "--error-format=json",
         "--out-dir", output, path], capture_output=True, timeout=180,
        cwd=root, env=dict(os.environ, CLIPPY_CONF_DIR=str(root)))
    findings = Counter()
    errors = []
    for line in process.stderr.splitlines():
        message = json.loads(line)
        code = message.get("code")
        if code and code["code"] in names:
            primary, = (span for span in message["spans"] if span["is_primary"])
            site = Finding(code["code"], "main.rs", primary["line_start"],
                           primary["column_start"], message["level"])
            findings[(site, message["message"])] += 1
            if message["level"] == "error":
                errors.append(message)
        elif message["level"] == "error" and not message["message"].startswith("aborting due to "):
            errors.append(message)
    if process.returncode != int(bool(errors)):
        raise ValueError(("edition 2021 driver status", process.returncode, errors))
    require("expected names in edition 2021 driver", names if expected_names is None else expected_names,
            {site.lint for site, _ in findings})
    return findings


def cargo_driver(root, source, names, target, expected_names=None):
    """Build only a synthetic oracle project with the cached parking_lot source."""
    (root / "main.rs").write_text(source)
    process = subprocess.run(
        ["cargo", "clippy", "--offline", "--manifest-path", root / "Cargo.toml",
         "--message-format=json"], capture_output=True, timeout=300,
        cwd=root, env=dict(os.environ, CLIPPY_CONF_DIR=str(root),
                           CARGO_TARGET_DIR=str(target), CARGO_NET_OFFLINE="true"))
    findings = Counter()
    errors = []
    for line in process.stdout.splitlines():
        message = json.loads(line)
        if message.get("reason") != "compiler-message":
            continue
        diagnostic = message["message"]
        code = diagnostic.get("code")
        if code and code["code"] in names:
            primary, = (span for span in diagnostic["spans"] if span["is_primary"])
            site = Finding(code["code"], "main.rs", primary["line_start"],
                           primary["column_start"], diagnostic["level"])
            findings[(site, diagnostic["message"])] += 1
            if diagnostic["level"] == "error":
                errors.append(diagnostic)
        elif diagnostic["level"] == "error" and not diagnostic["message"].startswith("aborting due to "):
            errors.append(diagnostic)
    if process.returncode != (101 if errors else 0):
        raise ValueError(("parking_lot driver status", process.returncode, errors))
    require("expected parking_lot driver set", names if expected_names is None else expected_names,
            {site.lint for site, _ in findings})
    if root.joinpath("target").exists():
        raise ValueError("parking_lot oracle target leaked into its source root")
    return findings


def default_level_source(source):
    return "\n".join(
        line for line in source.splitlines()
        if not line.startswith("#![warn(")
    ) + "\n"


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="control"\nversion="0.1.0"\nedition="2021"\n'
            '[[bin]]\nname="control"\npath="main.rs"\ntest=false\n')
        names = NAMES - {"clippy::if_let_mutex", "clippy::let_underscore_lock"}
        expected = driver(root, SOURCE, names)
        old = old_edition_driver(root, SOURCE, {"clippy::if_let_mutex"})
        expected.update(old)
        require("positive standard driver set", NAMES - {"clippy::let_underscore_lock"},
                {site.lint for site, _ in expected})
        clean_expected = driver(root, CLEAN, names)
        clean_expected.update(old_edition_driver(
            root, CLEAN, {"clippy::if_let_mutex"}, expected_names=set()))
        report = check(root, SOURCE, names | {"clippy::if_let_mutex"}, expected)
        clean = check(root, CLEAN, names | {"clippy::if_let_mutex"}, clean_expected)
        edits(root, (SOURCE, report), (CLEAN, clean))
        clippy_report = check(root, SOURCE, names | {"clippy::if_let_mutex"}, expected, clippy=True)
        clippy_clean = check(root, CLEAN, names | {"clippy::if_let_mutex"}, clean_expected, clippy=True)
        edits(root, (SOURCE, clippy_report), (CLEAN, clippy_clean), clippy=True)
        default_source = default_level_source(SOURCE)
        default_expected = driver(root, default_source, names)
        default_expected.update(old_edition_driver(root, default_source,
                                                   {"clippy::if_let_mutex"}))
        default_report = check(root, default_source, NAMES - {"clippy::let_underscore_lock"},
                               default_expected)
        default_clippy_report = check(root, default_source,
                                      NAMES - {"clippy::let_underscore_lock"},
                                      default_expected, clippy=True)
        default_clean = check(root, default_level_source(CLEAN),
                              NAMES - {"clippy::let_underscore_lock"}, Counter())
        default_clippy_clean = check(root, default_level_source(CLEAN),
                                     NAMES - {"clippy::let_underscore_lock"}, Counter(),
                                     clippy=True)
        edits(root, (default_source, default_report),
              (default_level_source(CLEAN), default_clean))
        edits(root, (default_source, default_clippy_report),
              (default_level_source(CLEAN), default_clippy_clean), clippy=True)
        suppressed = SOURCE.replace("#![warn(", "#![allow(", 1)
        denied = SOURCE.replace("#![warn(", "#![deny(", 1)
        suppressed_expected = driver(root, suppressed, names)
        suppressed_expected.update(old_edition_driver(
            root, suppressed, {"clippy::if_let_mutex"}, expected_names=set()))
        denied_expected = driver(root, denied, names)
        denied_expected.update(old_edition_driver(root, denied, {"clippy::if_let_mutex"}))
        check(root, suppressed, NAMES, suppressed_expected)
        check(root, denied, NAMES, denied_expected)
        check(root, suppressed, NAMES, suppressed_expected, clippy=True)
        check(root, denied, NAMES, denied_expected, clippy=True)
        compare_served(Path("target/release/whippy").resolve(), root,
                       root.parent / "cache", root / "main.rs",
                       [report, clean, report])

        edition_root = package(folder / "edition-2024")
        (edition_root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="control_edition_2024"\nversion="0.1.0"\nedition="2024"\n'
            '[[bin]]\nname="control_edition_2024"\npath="main.rs"\ntest=false\n')
        (edition_root / "Cargo.lock").write_text(
            'version = 4\n\n[[package]]\nname = "control_edition_2024"\nversion = "0.1.0"\n')
        edition_names = NAMES - {"clippy::let_underscore_lock"}
        edition_source = SOURCE
        edition_expected = driver(edition_root, edition_source, edition_names - {"clippy::if_let_mutex"})
        require("edition 2024 disables if_let_mutex", Counter(),
                locations(old_edition_driver(edition_root, edition_source,
                                             {"clippy::if_let_mutex"},
                                             expected_names=set(), edition=2024)))
        edition_report = check(edition_root, edition_source, edition_names, edition_expected)
        edition_clippy = check(edition_root, edition_source, edition_names, edition_expected, clippy=True)

        oracle_parent = folder / "parking-oracle-parent"
        oracle = package(oracle_parent)
        oracle_manifest = '[workspace]\n[package]\nname="parking_control"\nversion="0.1.0"\nedition="2021"\n'
        oracle_manifest += '[[bin]]\nname="parking_control"\npath="main.rs"\ntest=false\n'
        oracle_manifest += '[dependencies]\nparking_lot = "=0.13.0"\n'
        (oracle / "Cargo.toml").write_text(oracle_manifest)
        target = folder / "parking-driver-target"
        parking_names = {"clippy::let_underscore_lock"}
        parking_expected = cargo_driver(oracle, PARKING_SOURCE, parking_names, target)
        require("all seven positive driver names", NAMES,
                {site.lint for site, _ in expected + parking_expected})
        parking_clean_expected = cargo_driver(oracle, PARKING_CLEAN, parking_names, target,
                                              expected_names=set())
        inspected_parent = folder / "parking-inspected-parent"
        inspected = package(inspected_parent)
        (inspected / "Cargo.toml").write_text(oracle_manifest)
        (inspected / "Cargo.lock").write_bytes((oracle / "Cargo.lock").read_bytes())
        parking_report = check(inspected, PARKING_SOURCE, parking_names, parking_expected)
        parking_clean = check(inspected, PARKING_CLEAN, parking_names, parking_clean_expected)
        edits(inspected, (PARKING_SOURCE, parking_report), (PARKING_CLEAN, parking_clean))
        parking_clippy_report = check(inspected, PARKING_SOURCE, parking_names,
                                      parking_expected, clippy=True)
        parking_clippy_clean = check(inspected, PARKING_CLEAN, parking_names,
                                     parking_clean_expected, clippy=True)
        edits(inspected, (PARKING_SOURCE, parking_clippy_report),
              (PARKING_CLEAN, parking_clippy_clean), clippy=True)
        parking_default_source = default_level_source(PARKING_SOURCE)
        parking_default_expected = cargo_driver(oracle, parking_default_source,
                                                parking_names, target)
        parking_default_report = check(inspected, parking_default_source,
                                       parking_names, parking_default_expected)
        parking_default_clippy_report = check(inspected, parking_default_source,
                                              parking_names, parking_default_expected,
                                              clippy=True)
        parking_clean_default = check(inspected, default_level_source(PARKING_CLEAN),
                                      parking_names, Counter())
        parking_clean_default_clippy = check(inspected,
                                             default_level_source(PARKING_CLEAN),
                                             parking_names, Counter(), clippy=True)
        edits(inspected, (parking_default_source, parking_default_report),
              (default_level_source(PARKING_CLEAN), parking_clean_default))
        edits(inspected, (parking_default_source, parking_default_clippy_report),
              (default_level_source(PARKING_CLEAN), parking_clean_default_clippy),
              clippy=True)
        parking_suppressed = PARKING_SOURCE.replace(
            "#![warn(clippy::let_underscore_lock)]",
            "#![allow(clippy::let_underscore_lock)]", 1)
        parking_denied = PARKING_SOURCE.replace(
            "#![warn(clippy::let_underscore_lock)]",
            "#![deny(clippy::let_underscore_lock)]", 1)
        parking_suppressed_expected = cargo_driver(oracle, parking_suppressed,
                                                  parking_names, target, expected_names=set())
        parking_denied_expected = cargo_driver(oracle, parking_denied,
                                               parking_names, target)
        check(inspected, parking_suppressed, parking_names, parking_suppressed_expected)
        check(inspected, parking_denied, parking_names, parking_denied_expected)
        check(inspected, parking_suppressed, parking_names,
              parking_suppressed_expected, clippy=True)
        check(inspected, parking_denied, parking_names,
              parking_denied_expected, clippy=True)
        compare_served(Path("target/release/whippy").resolve(), inspected,
                       inspected.parent / "cache", inspected / "main.rs",
                       [parking_report, parking_clean, parking_report])
        print("pinned seven-name set, edition gate, parking_lot identity, levels and served reversals compared")


if __name__ == "__main__":
    main()
