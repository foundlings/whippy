"""Compare direct synchronization diagnostics with the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
import json
import os
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))

from edit_observations import compare_served
from nagz_differential import Finding, require
from dependency_controls import metadata_only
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
    start = source.index("#![warn(")
    end = source.index(")]", start) + 2
    return source[:start] + source[end:]


def main():
    workspace = Path(__file__).resolve().parents[1]
    with TemporaryDirectory(dir=workspace / "scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        (root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="control"\nversion="0.1.0"\nedition="2021"\n'
            '[[bin]]\nname="control"\npath="main.rs"\ntest=false\n')
        names = NAMES - {"clippy::if_let_mutex", "clippy::let_underscore_lock"}

        # Complete every pinned-driver oracle call before asking Whippy to compare.
        expected = driver(root.parent, SOURCE, names)
        old = old_edition_driver(root.parent, SOURCE, {"clippy::if_let_mutex"})
        expected.update(old)
        clean_expected = driver(root.parent, CLEAN, names)
        clean_expected.update(old_edition_driver(
            root.parent, CLEAN, {"clippy::if_let_mutex"}, expected_names=set()))
        require("clean standard oracle is quiet", set(),
                {site.lint for site, _ in clean_expected})

        default_source = default_level_source(SOURCE)
        default_expected = driver(root.parent, default_source, names)
        default_expected.update(old_edition_driver(
            root.parent, default_source, {"clippy::if_let_mutex"}))
        default_clean_source = default_level_source(CLEAN)
        default_clean_expected = driver(root.parent, default_clean_source, names)
        default_clean_expected.update(old_edition_driver(
            root.parent, default_clean_source, {"clippy::if_let_mutex"}, expected_names=set()))
        require("default clean standard oracle is quiet", set(),
                {site.lint for site, _ in default_clean_expected})
        require("default standard positives are present",
                NAMES - {"clippy::let_underscore_lock"},
                {site.lint for site, _ in default_expected})

        suppressed = SOURCE.replace("#![warn(", "#![allow(", 1)
        denied = SOURCE.replace("#![warn(", "#![deny(", 1)
        suppressed_expected = driver(root.parent, suppressed, names)
        suppressed_expected.update(old_edition_driver(
            root.parent, suppressed, {"clippy::if_let_mutex"}, expected_names=set()))
        denied_expected = driver(root.parent, denied, names)
        denied_expected.update(old_edition_driver(
            root.parent, denied, {"clippy::if_let_mutex"}))
        require("suppressed standard oracle is quiet", set(),
                {site.lint for site, _ in suppressed_expected})
        require("denied standard oracle reports every lint",
                NAMES - {"clippy::let_underscore_lock"},
                {site.lint for site, _ in denied_expected})

        (folder / "edition-2024").mkdir()
        edition_root = package(folder / "edition-2024")
        (edition_root / "Cargo.toml").write_text(
            '[workspace]\n[package]\nname="control_edition_2024"\nversion="0.1.0"\nedition="2024"\n'
            '[[bin]]\nname="control_edition_2024"\npath="main.rs"\ntest=false\n')
        (edition_root / "Cargo.lock").write_text(
            'version = 4\n\n[[package]]\nname = "control_edition_2024"\nversion = "0.1.0"\n')
        edition_names = NAMES - {"clippy::let_underscore_lock"}
        edition_expected = driver(
            edition_root.parent, SOURCE, edition_names - {"clippy::if_let_mutex"})
        require("edition 2024 standard positives are present", edition_names - {"clippy::if_let_mutex"},
                {site.lint for site, _ in edition_expected})
        edition_iflet = old_edition_driver(
            edition_root.parent, SOURCE, {"clippy::if_let_mutex"},
            expected_names=set(), edition=2024)

        (folder / "parking-oracle-parent").mkdir()
        oracle = package(folder / "parking-oracle-parent")
        oracle_manifest = (
            '[workspace]\n[package]\nname="parking_control"\nversion="0.1.0"\nedition="2021"\n'
            '[[bin]]\nname="parking_control"\npath="main.rs"\ntest=false\n'
            '[dependencies]\nparking_lot = "=0.13.0"\n')
        (oracle / "Cargo.toml").write_text(oracle_manifest)
        target = folder / "parking-driver-target"
        parking_names = {"clippy::let_underscore_lock"}
        parking_expected = cargo_driver(oracle, PARKING_SOURCE, parking_names, target)
        parking_clean_expected = cargo_driver(
            oracle, PARKING_CLEAN, parking_names, target, expected_names=set())
        require("parking clean oracle is quiet", set(),
                {site.lint for site, _ in parking_clean_expected})
        parking_default_source = default_level_source(PARKING_SOURCE)
        parking_default_expected = cargo_driver(
            oracle, parking_default_source, parking_names, target)
        parking_clean_default_source = default_level_source(PARKING_CLEAN)
        parking_clean_default_expected = cargo_driver(
            oracle, parking_clean_default_source, parking_names, target,
            expected_names=set())
        require("default parking clean oracle is quiet", set(),
                {site.lint for site, _ in parking_clean_default_expected})
        require("default parking positive is present", parking_names,
                {site.lint for site, _ in parking_default_expected})
        parking_suppressed = PARKING_SOURCE.replace(
            "#![warn(clippy::let_underscore_lock)]",
            "#![allow(clippy::let_underscore_lock)]", 1)
        parking_denied = PARKING_SOURCE.replace(
            "#![warn(clippy::let_underscore_lock)]",
            "#![deny(clippy::let_underscore_lock)]", 1)
        parking_suppressed_expected = cargo_driver(
            oracle, parking_suppressed, parking_names, target, expected_names=set())
        parking_denied_expected = cargo_driver(
            oracle, parking_denied, parking_names, target)
        require("suppressed parking oracle is quiet", set(),
                {site.lint for site, _ in parking_suppressed_expected})
        require("denied parking oracle reports its lint", parking_names,
                {site.lint for site, _ in parking_denied_expected})

        expected_names = {site.lint for site, _ in expected + parking_expected}
        require("all seven pinned lints have positives", NAMES, expected_names)
        required_positive_counts = (
            Counter({name: 1 for name in NAMES - parking_names})
            + Counter({"clippy::let_underscore_lock": 3})
        )
        positive_counts = Counter()
        unique_primary_sites = {}
        for findings in (expected, parking_expected):
            for (site, _), count in findings.items():
                positive_counts[site.lint] += count
                if count:
                    unique_primary_sites.setdefault(site.lint, set()).add(site)
        unique_counts = Counter({name: len(sites)
                                 for name, sites in unique_primary_sites.items()})
        require("nonempty exact primary sites for each lint",
                required_positive_counts, positive_counts)
        require("distinct pinned primary sites for each lint",
                required_positive_counts, unique_counts)
        require("edition 2024 suppresses if_let_mutex", Counter(), locations(edition_iflet))

        # Keep the oracle source and Whippy-inspected package in distinct roots.
        (folder / "parking-inspected-parent").mkdir()
        inspected = package(folder / "parking-inspected-parent")
        (inspected / "Cargo.toml").write_text(oracle_manifest)
        (inspected / "Cargo.lock").write_bytes((oracle / "Cargo.lock").read_bytes())

        with metadata_only(inspected):
            report = check(root, SOURCE, names | {"clippy::if_let_mutex"}, expected)
            clean = check(root, CLEAN, names | {"clippy::if_let_mutex"}, clean_expected)
            edits(root, (SOURCE, report), (CLEAN, clean))
            clippy_report = check(
                root, SOURCE, names | {"clippy::if_let_mutex"}, expected, clippy=True)
            clippy_clean = check(
                root, CLEAN, names | {"clippy::if_let_mutex"}, clean_expected, clippy=True)
            edits(root, (SOURCE, clippy_report), (CLEAN, clippy_clean), clippy=True)

            default_report = check(root, default_source, names | {"clippy::if_let_mutex"},
                                   default_expected)
            default_clippy_report = check(
                root, default_source, names | {"clippy::if_let_mutex"},
                default_expected, clippy=True)
            default_clean = check(
                root, default_clean_source, names | {"clippy::if_let_mutex"},
                default_clean_expected)
            default_clippy_clean = check(
                root, default_clean_source, names | {"clippy::if_let_mutex"},
                default_clean_expected, clippy=True)
            edits(root, (default_source, default_report),
                  (default_clean_source, default_clean))
            edits(root, (default_source, default_clippy_report),
                  (default_clean_source, default_clippy_clean), clippy=True)

            check(root, suppressed, NAMES, suppressed_expected)
            check(root, denied, NAMES, denied_expected)
            check(root, suppressed, NAMES, suppressed_expected, clippy=True)
            check(root, denied, NAMES, denied_expected, clippy=True)
            compare_served(Path("target/release/whippy").resolve(), root,
                           root.parent / "cache", root / "main.rs",
                           [(SOURCE, report), (CLEAN, clean), (SOURCE, report)])

            edition_report = check(edition_root, SOURCE, edition_names, edition_expected)
            edition_clippy = check(
                edition_root, SOURCE, edition_names, edition_expected, clippy=True)

            parking_report = check(inspected, PARKING_SOURCE, parking_names, parking_expected)
            parking_clean = check(inspected, PARKING_CLEAN, parking_names, parking_clean_expected)
            edits(inspected, (PARKING_SOURCE, parking_report), (PARKING_CLEAN, parking_clean))
            parking_clippy_report = check(
                inspected, PARKING_SOURCE, parking_names, parking_expected, clippy=True)
            parking_clippy_clean = check(
                inspected, PARKING_CLEAN, parking_names, parking_clean_expected, clippy=True)
            edits(inspected, (PARKING_SOURCE, parking_clippy_report),
                  (PARKING_CLEAN, parking_clippy_clean), clippy=True)

            parking_default_report = check(
                inspected, parking_default_source, parking_names, parking_default_expected)
            parking_default_clippy_report = check(
                inspected, parking_default_source, parking_names,
                parking_default_expected, clippy=True)
            parking_clean_default = check(
                inspected, parking_clean_default_source, parking_names,
                parking_clean_default_expected)
            parking_clean_default_clippy = check(
                inspected, parking_clean_default_source, parking_names,
                parking_clean_default_expected, clippy=True)
            edits(inspected, (parking_default_source, parking_default_report),
                  (parking_clean_default_source, parking_clean_default))
            edits(inspected, (parking_default_source, parking_default_clippy_report),
                  (parking_clean_default_source, parking_clean_default_clippy), clippy=True)

            check(inspected, parking_suppressed, parking_names, parking_suppressed_expected)
            check(inspected, parking_denied, parking_names, parking_denied_expected)
            check(inspected, parking_suppressed, parking_names,
                  parking_suppressed_expected, clippy=True)
            check(inspected, parking_denied, parking_names,
                  parking_denied_expected, clippy=True)
            compare_served(Path("target/release/whippy").resolve(), inspected,
                           inspected.parent / "cache", inspected / "main.rs",
                           [(PARKING_SOURCE, parking_report), (PARKING_CLEAN, parking_clean), (PARKING_SOURCE, parking_report)])
            print("seven pinned positive sets, clean negatives, edition, levels and reversals compared")

if __name__ == "__main__":
    main()
