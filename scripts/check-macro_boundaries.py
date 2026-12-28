"""Compare written macro, assembly and C string cases with pinned Clippy."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile
from rule_controls import check, edits, locations, package, require

SHORT_NAMES = (
    "pointers_in_nomem_asm_block", "crate_in_macro_def", "macro_metavars_in_unsafe",
    "manual_c_str_literals", "strlen_on_c_strings", "nonstandard_macro_braces",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::pointers_in_nomem_asm_block, clippy::crate_in_macro_def,
 clippy::macro_metavars_in_unsafe, clippy::manual_c_str_literals,
 clippy::strlen_on_c_strings, clippy::nonstandard_macro_braces)]
use core::arch::asm;
#[macro_export] macro_rules! bad_crate { () => { crate::VALUE }; }
#[macro_export] macro_rules! good_crate { () => { $crate::VALUE }; }
#[macro_export] macro_rules! bad_unsafe { ($value:expr) => { unsafe { $value } }; }
#[macro_export] macro_rules! good_safe { ($value:expr) => { $value }; }
#[macro_export] macro_rules! shared { ($value:expr) => {{ $value; unsafe { $value } }}; }
#[doc(hidden)] #[macro_export] macro_rules! hidden_unsafe { ($value:expr) => { unsafe { $value } }; }
fn asm_case(pointer: *const u8) { unsafe { asm!("{pointer}", pointer = in(reg) pointer, options(nomem)); } }
fn asm_integer() { unsafe { asm!("", in(reg) 7, options(nomem)); } }
fn asm_readonly(pointer: *const u8) { unsafe { asm!("{pointer}", pointer = in(reg) pointer, options(readonly)); } }
fn braces() { let _ = vec!{1, 2}; }
fn manual_c_string() { let _ = b"hello\0".as_ptr().cast::<core::ffi::c_char>(); let _ = b"plain".as_ptr(); }
fn c_string(value: &std::ffi::CStr) { unsafe { let _ = libc::strlen(value.as_ptr()); } }
struct PretendCString;
impl PretendCString { fn as_ptr(&self) -> *const core::ffi::c_char { core::ptr::null() } }
mod fake_libc { pub unsafe fn strlen(_: *const core::ffi::c_char) -> usize { 0 } }
fn quiet_cases(value: &PretendCString) { let _ = vec![1, 2]; let _ = good_safe!(3); let _ = shared!(5); let _ = hidden_unsafe!(4); unsafe { let _ = fake_libc::strlen(value.as_ptr()); } }
pub const VALUE: u8 = 1;
fn main() { let _ = bad_unsafe!(3); }
'''
CLEAN = r'''#![allow(dead_code)]
use core::arch::asm;
fn clean(value: usize) { let _ = vec![value]; unsafe { asm!("", in(reg) 2, options(nomem)); } }
fn main() {}
'''


def cargo_driver(root, text, names):
    (root / "main.rs").write_text(text)
    process = subprocess.run(
        ["cargo", "clippy", "--offline", "--message-format=json", "--manifest-path", str(root / "Cargo.toml")],
        capture_output=True, text=True, timeout=240,
        env=dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(root.parent / "oracle-target")),
    )
    findings = Counter()
    errors = []
    for line in process.stdout.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        if message.get("reason") != "compiler-message":
            continue
        diagnostic = message["message"]
        code = diagnostic.get("code")
        if code and code["code"] in names:
            primaries = [span for span in diagnostic["spans"] if span["is_primary"]]
            if not primaries:
                raise ValueError(("missing primary span", diagnostic))
            for primary in primaries:
                site = Finding(code["code"], primary["file_name"], primary["line_start"],
                               primary["column_start"], diagnostic["level"])
                findings[site] += 1
        elif diagnostic["level"] == "error" and not diagnostic["message"].startswith("aborting due to "):
            errors.append(diagnostic["message"])
    if errors:
        raise ValueError(("oracle compiler errors", errors))
    expected_status = 101 if any(site.level == "error" for site in findings) else 0
    if process.returncode != expected_status:
        raise ValueError(("oracle status", process.returncode, expected_status, process.stderr))
    return findings


def package_with_libc(folder):
    root = package(folder)
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="control"\nversion="0.1.0"\nedition="2024"\n'
        '[[bin]]\nname="control"\npath="main.rs"\ntest=false\n'
        '[dependencies]\nlibc = "=0.2.192"\n'
    )
    (root / "Cargo.lock").unlink()
    return root


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package_with_libc(folder)
        original_driver = cargo_driver(root, SOURCE, NAMES)
        observed = {site.lint for site in locations(original_driver)}
        require("explicit six-lint original driver set", set(NAMES), observed)
        clean_driver = cargo_driver(root, CLEAN, NAMES)
        require("clean driver negatives", Counter(), locations(clean_driver))
        original = check(root, SOURCE, NAMES, original_driver)
        check(root, SOURCE, NAMES, original_driver, clippy=True)
        clean = check(root, CLEAN, NAMES, clean_driver)
        check(root, CLEAN, NAMES, clean_driver, clippy=True)
        edits(root, (SOURCE, original), (CLEAN, clean))
        suppressed = SOURCE.replace(
            "#![warn(clippy::pointers_in_nomem_asm_block, clippy::crate_in_macro_def,\n clippy::macro_metavars_in_unsafe, clippy::manual_c_str_literals,\n clippy::strlen_on_c_strings, clippy::nonstandard_macro_braces)]",
            "#![allow(clippy::pointers_in_nomem_asm_block, clippy::crate_in_macro_def,\n clippy::macro_metavars_in_unsafe, clippy::manual_c_str_literals,\n clippy::strlen_on_c_strings, clippy::nonstandard_macro_braces)]",
        )
        suppressed_driver = cargo_driver(root, suppressed, NAMES)
        require("full suppression", Counter(), locations(suppressed_driver))
        check(root, suppressed, NAMES, suppressed_driver)
        changed = SOURCE.replace("fn braces()", "#[deny(clippy::nonstandard_macro_braces)]\nfn braces()", 1)
        changed_driver = cargo_driver(root, changed, NAMES)
        escalated = [site for site in locations(changed_driver) if site.lint == "clippy::nonstandard_macro_braces"]
        if len(escalated) != 1 or escalated[0].level != "error":
            raise ValueError(("deny escalation", changed_driver))
        check(root, changed, NAMES, changed_driver)
        check(root, changed, NAMES, changed_driver, clippy=True)
        print("six driver positives, strict negatives, both profiles, suppression, escalation and served reversal")


if __name__ == "__main__":
    main()
