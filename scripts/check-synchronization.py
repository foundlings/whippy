"""Compare direct synchronization diagnostics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import json
import os
import subprocess
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import Finding, parse_whippy, require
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
CLIPPY_NAMES = {f"clippy::{name}" for name in SHORT_NAMES if name != "let_underscore_lock"}
NAMES = CLIPPY_NAMES | {"let_underscore_lock"}
SOURCE = r'''#![allow(dead_code, unused_variables, unused_mut)]
#![warn(clippy::if_let_mutex, let_underscore_lock, clippy::await_holding_lock,
    clippy::await_holding_refcell_ref, clippy::arc_with_non_send_sync,
    clippy::readonly_write_lock, clippy::mut_mutex_lock)]
use std::cell::RefCell;
use std::sync::{Arc, Mutex, RwLock};

async fn wait() {}
fn if_let_lock(mutex: &Mutex<Result<u8, ()>>) {
    if let Ok(value) = mutex.lock() { let _ = value; } else { let _ = mutex.lock(); }
}
fn discarded(mutex: &Mutex<()>) { let _ = mutex.lock(); }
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
fn mutable_lock() {
    let mut lock = Mutex::new(1_u8);
    let guard = lock.lock().unwrap();
    drop(guard);
}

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
#![warn(clippy::if_let_mutex, let_underscore_lock, clippy::await_holding_lock,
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


def old_edition_driver(root, source, names):
    """Run the pinned driver in 2021 for if_let_mutex's edition gate."""
    path = root / "main.rs"
    path.write_text(source)
    process = subprocess.run(
        ["clippy-driver", "--edition=2021", "--emit=metadata", "--error-format=json",
         "--out-dir", root, path], capture_output=True, timeout=180,
        cwd=root, env=dict(os.environ, CLIPPY_CONF_DIR=str(root)))
    findings = Counter()
    for line in process.stderr.splitlines():
        message = json.loads(line)
        code = message.get("code")
        if code and code["code"] in names:
            primary, = (span for span in message["spans"] if span["is_primary"])
            site = Finding(code["code"], "main.rs", primary["line_start"],
                           primary["column_start"], message["level"])
            findings[(site, message["message"])] += 1
        elif message["level"] == "error" and not message["message"].startswith("aborting due to "):
            raise ValueError(message)
    require("expected names in edition 2021 driver", names,
            {site.lint for site, _ in findings})
    return findings


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory))
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="control"\nversion="0.1.0"\nedition="2021"\n'
            '[[bin]]\nname="control"\npath="main.rs"\ntest=false\n')
        names = {name for name in NAMES if name != "clippy::if_let_mutex"}
        expected = driver(root, SOURCE, names)
        old = old_edition_driver(root, SOURCE, {"clippy::if_let_mutex"})
        expected.update(old)
        require("positive driver set", NAMES,
                {site.lint for site, _ in expected})
        clean_expected = driver(root, CLEAN, names)
        clean_expected.update(old_edition_driver(root, CLEAN, {"clippy::if_let_mutex"}))
        report = check(root, SOURCE, NAMES, expected)
        clean = check(root, CLEAN, NAMES, clean_expected)
        edits(root, (SOURCE, report), (CLEAN, clean))
        clippy_report = check(root, SOURCE, NAMES, expected, clippy=True)
        clippy_clean = check(root, CLEAN, NAMES, clean_expected, clippy=True)
        edits(root, (SOURCE, clippy_report), (CLEAN, clippy_clean), clippy=True)
        suppressed = SOURCE.replace("#![warn(", "#![allow(", 1)
        denied = SOURCE.replace("#![warn(", "#![deny(", 1)
        suppressed_expected = driver(root, suppressed, names)
        suppressed_expected.update(old_edition_driver(root, suppressed, {"clippy::if_let_mutex"}))
        denied_expected = driver(root, denied, names)
        denied_expected.update(old_edition_driver(root, denied, {"clippy::if_let_mutex"}))
        check(root, suppressed, NAMES, suppressed_expected)
        check(root, denied, NAMES, denied_expected)
        check(root, suppressed, NAMES, suppressed_expected, clippy=True)
        check(root, denied, NAMES, denied_expected, clippy=True)
        compare_served(Path("target/release/whippy").resolve(), root,
                       root.parent / "cache", root / "main.rs",
                       [report, clean, report])
        print("pinned seven-name set, allow/deny levels and clean edit reversal compared")


if __name__ == "__main__":
    main()
