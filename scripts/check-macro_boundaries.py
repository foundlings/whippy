"""Compare six macro, assembly and C string cases with pinned Clippy."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

SCRIPTS = Path(__file__).resolve().parents[1] / "scripts"
sys.path.insert(0, str(SCRIPTS))
from dependency_controls import metadata_only
from edit_observations import compare_served
from rule_controls import BINARY, Finding, check, locations, package, require

SHORT_NAMES = (
    "pointers_in_nomem_asm_block",
    "crate_in_macro_def",
    "macro_metavars_in_unsafe",
    "manual_c_str_literals",
    "strlen_on_c_strings",
    "nonstandard_macro_braces",
)
NAMES = {f"clippy::{name}" for name in SHORT_NAMES}
EXPECTED_LINT_COUNTS = Counter({name: 1 for name in NAMES})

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
fn asm_integer() { unsafe { asm!("{value}", value = in(reg) 7, options(nomem)); } }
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
fn clean(value: usize) { let _ = vec![value]; unsafe { asm!("{value}", value = in(reg) 2, options(nomem)); } }
fn main() {}
'''


def cargo_driver(root, source, names):
    (root / "main.rs").write_text(source)
    process = subprocess.run(
        [
            "cargo",
            "clippy",
            "--offline",
            "--message-format=json",
            "--manifest-path",
            str(root / "Cargo.toml"),
        ],
        capture_output=True,
        text=True,
        timeout=240,
        env=dict(
            os.environ,
            CARGO_NET_OFFLINE="true",
            CARGO_TARGET_DIR=str(root.parent / "oracle-target"),
        ),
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
                site = Finding(
                    code["code"],
                    primary["file_name"],
                    primary["line_start"],
                    primary["column_start"],
                    diagnostic["level"],
                )
                findings[site] += 1
        elif diagnostic["level"] == "error" and not diagnostic["message"].startswith(
            "aborting due to "
        ):
            errors.append(diagnostic["message"])
    if errors:
        raise ValueError(("oracle compiler errors", errors))
    expected_status = 101 if any(site.level == "error" for site in findings) else 0
    if process.returncode != expected_status:
        raise ValueError(("oracle status", process.returncode, expected_status, process.stderr))
    return Counter({(site, ""): count for site, count in findings.items()})


def package_with_libc(folder):
    root = package(folder)
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname="control"\nversion="0.1.0"\nedition="2024"\n'
        '[[bin]]\nname="control"\npath="main.rs"\ntest=false\n'
        '[dependencies]\nlibc = "=0.2.192"\n'
    )
    (root / "Cargo.lock").unlink()
    return root


def require_lint_set(label, driver_findings):
    counts = Counter()
    for site, count in locations(driver_findings).items():
        counts[site.lint] += count
        if site.level != "warning" or site.path != "main.rs":
            raise ValueError((label, "unexpected default level or source", site))
    if counts != EXPECTED_LINT_COUNTS:
        raise ValueError((label, "per-lint nonempty driver sites", EXPECTED_LINT_COUNTS, counts))


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package_with_libc(folder)
        (folder / "oracle").mkdir()
        oracle = package_with_libc(folder / "oracle")

        original_driver = cargo_driver(oracle, SOURCE, NAMES)
        require_lint_set("original driver sites", original_driver)
        clean_driver = cargo_driver(oracle, CLEAN, NAMES)
        require("clean driver negatives", Counter(), locations(clean_driver))

        (root / "Cargo.lock").write_bytes((oracle / "Cargo.lock").read_bytes())
        with metadata_only(root):
            original = check(root, SOURCE, NAMES, original_driver)
            check(root, SOURCE, NAMES, original_driver, clippy=True)
            clean = check(root, CLEAN, NAMES, clean_driver)
            check(root, CLEAN, NAMES, clean_driver, clippy=True)

            suppressed = SOURCE.replace(
                "#![warn(clippy::pointers_in_nomem_asm_block, clippy::crate_in_macro_def,\n"
                " clippy::macro_metavars_in_unsafe, clippy::manual_c_str_literals,\n"
                " clippy::strlen_on_c_strings, clippy::nonstandard_macro_braces)]",
                "#![allow(clippy::pointers_in_nomem_asm_block, clippy::crate_in_macro_def,\n"
                " clippy::macro_metavars_in_unsafe, clippy::manual_c_str_literals,\n"
                " clippy::strlen_on_c_strings, clippy::nonstandard_macro_braces)]",
            )
            if suppressed == SOURCE:
                raise ValueError("suppression edit did not change the lint attribute")
            suppressed_driver = cargo_driver(oracle, suppressed, NAMES)
            require("full suppression", Counter(), locations(suppressed_driver))
            suppressed_report = check(root, suppressed, NAMES, suppressed_driver)

            changed = SOURCE.replace(
                "fn braces()",
                "#[deny(clippy::nonstandard_macro_braces)]\nfn braces()",
                1,
            )
            changed_driver = cargo_driver(oracle, changed, NAMES)
            escalated = Counter(
                {
                    site: count
                    for site, count in locations(changed_driver).items()
                    if site.lint == "clippy::nonstandard_macro_braces"
                }
            )
            if sum(escalated.values()) != 1 or any(site.level != "error" for site in escalated):
                raise ValueError(("deny escalation", changed_driver))
            changed_report = check(root, changed, NAMES, changed_driver)
            check(root, changed, NAMES, changed_driver, clippy=True)

            compare_served(
                BINARY, root, root.parent / "cache", root / "main.rs",
                [(SOURCE, original),
                (suppressed, suppressed_report),
                (changed, changed_report),
                (CLEAN, clean),
                (SOURCE, original)],
            )
            print("six per-lint driver positives, strict negatives, suppression, escalation and served edit reversals")


if __name__ == "__main__":
    main()
