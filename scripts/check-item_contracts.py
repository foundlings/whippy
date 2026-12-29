#!/usr/bin/env python3
"""Compare direct item contract controls with pinned Clippy and Whippy."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from dependency_controls import metadata_only
from rule_controls import BINARY, check, driver, edits, locations, package, require
from nagz_differential import Finding

NAMES = {f"clippy::{name}" for name in (
    "default_constructed_unit_structs", "derivable_impls", "serde_api_misuse",
    "builtin_type_shadow", "unsafe_removed_from_name",
)}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::default_constructed_unit_structs, clippy::derivable_impls,
    clippy::serde_api_misuse, clippy::builtin_type_shadow,
    clippy::unsafe_removed_from_name)]
struct Empty;
#[derive(Default)] struct DerivedEmpty;
impl DerivedEmpty { fn make() -> Self { Self::default() } }
struct Settings { enabled: bool, count: u8 }
impl Default for Settings {
    fn default() -> Self { Self { enabled: false, count: 0 } }
}
mod serde {
    pub mod de {
        pub trait Visitor<'de> {
            fn visit_str(&self, _: &str) -> Result<(), ()> { Ok(()) }
            fn visit_string(&self, _: String) -> Result<(), ()> { Ok(()) }
        }
    }
}
struct LocalVisitor;
impl<'de> serde::de::Visitor<'de> for LocalVisitor {
    fn visit_string(&self, _: String) -> Result<(), ()> { Ok(()) }
}
fn builtin_shadow<f32>(value: f32) { let _ = value; }
mod api { pub fn unsafe_read() {} }
use api::unsafe_read as read;
mod user { pub trait Default { fn make() {} } }
struct Local;
impl user::Default for Local { fn make() {} }
struct NonEmpty(u8);
impl Default for NonEmpty { fn default() -> Self { Self(1) } }
fn quiet() { let _ = NonEmpty::default(); }
fn main() {}
'''
CLEAN = r'''#![allow(dead_code)]
struct Empty;
#[derive(Default)] struct DerivedEmpty;
impl DerivedEmpty { fn make() -> Self { Self } }
struct Settings { enabled: bool, count: u8 }
impl Default for Settings {
    fn default() -> Self { Self { enabled: true, count: 1 } }
}
mod serde {
    pub mod de { pub trait Visitor<'de> { fn visit_str(&self, _: &str) -> Result<(), ()>; } }
}
struct TextVisitor;
impl<'de> serde::de::Visitor<'de> for TextVisitor {
    fn visit_str(&self, _: &str) -> Result<(), ()> { Ok(()) }
}
mod api { pub fn safe_read() {} }
use api::safe_read as read;
fn main() {}
'''
SERDE_SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::serde_api_misuse)]
extern crate serde;
struct TextVisitor;
impl<'de> serde::de::Visitor<'de> for TextVisitor {
    type Value = ();
    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("text")
    }
    fn visit_string<E>(self, _: String) -> Result<Self::Value, E>
    where E: serde::de::Error { Ok(()) }
}
fn main() {}
'''
SERDE_CLEAN = SERDE_SOURCE.replace(
    "    fn visit_string<E>",
    "    fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> where E: serde::de::Error { Ok(()) }\n    fn visit_string<E>",
    1,
)

def serde_driver(root, source):
    (root / "main.rs").write_text(source)
    result = subprocess.run(
        ["cargo", "clippy", "--offline", "--manifest-path", str(root / "Cargo.toml"),
         "--message-format=json"], capture_output=True, text=True, timeout=180,
         env=dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(root.parent / "oracle-target")))
    findings = Counter()
    unexpected_errors = []
    for line in result.stdout.splitlines():
        message = json.loads(line)
        diagnostic = message.get("message") if message.get("reason") == "compiler-message" else None
        if not diagnostic:
            continue
        code = diagnostic.get("code")
        if code is None or code.get("code") != "clippy::serde_api_misuse":
            if diagnostic.get("level") == "error" and not diagnostic.get("message", "").startswith("aborting due to "):
                unexpected_errors.append(diagnostic)
            continue
        primary, = [span for span in diagnostic["spans"] if span["is_primary"]]
        site = Finding(diagnostic["code"]["code"], "main.rs", primary["line_start"],
                       primary["column_start"], diagnostic["level"])
        findings[(site, diagnostic["message"])] += 1
    if unexpected_errors or (result.returncode and not any(site.level == "error" for site, _ in findings)):
        raise ValueError(("offline serde reference oracle failed", unexpected_errors, result.stderr))
    return findings


UNIT_DEFAULT = "clippy::default_constructed_unit_structs"
DEFAULT_DEMAND = r"""#![allow(dead_code)]
#![warn(clippy::default_constructed_unit_structs)]
#[derive(Default)]
struct Unit;
struct Custom;
impl Custom { fn default() -> Self { Self } }
fn ordinary(value: u32) -> u32 { value }
fn use_unit() { let _ = Unit::default(); }
fn uses_inherent() { let _ = Custom::default(); }
fn main() {
    ORDINARY_CALLS
}
""".replace("ORDINARY_CALLS", "let _ = ordinary(1);\n    " * 160)


def check_default_demand(root):
    reference = driver(root.parent, DEFAULT_DEMAND, {UNIT_DEFAULT})
    line, = (number for number, text in enumerate(DEFAULT_DEMAND.splitlines(), 1)
             if text.startswith("fn use_unit"))
    require("only the derived unit default warns", Counter({line: 1}),
            Counter(site.line for site in locations(reference).elements()))
    report = check(root, DEFAULT_DEMAND, {UNIT_DEFAULT}, reference, clippy=True)
    measured = subprocess.run(
        [BINARY, root, "--compat=clippy", "--message-format=json"],
        capture_output=True, timeout=180,
        env=dict(os.environ, WHIPPY_METRICS="1", WHIPPY_CACHE_DIR="", CARGO_NET_OFFLINE="true"))
    if measured.returncode != 0 or json.loads(measured.stdout) != report:
        raise ValueError("scanner metrics changed the unit default demand fixture report")
    prefix = b"whippy.scanner.v1 "
    record, = [json.loads(line.removeprefix(prefix)) for line in measured.stderr.splitlines()
               if line.startswith(prefix)]
    print("Unit-default demand extraction:", record["fact_extraction_ns"], "ns")


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        check_default_demand(root)
        (folder / "oracle").mkdir()
        oracle = package(folder / "oracle")
        manifest = (root / "Cargo.toml").read_text()
        (root / "Cargo.toml").write_text(
            manifest.replace("[[bin]]", '[dependencies]\nserde = "=1.0.230"\n\n[[bin]]', 1)
        )
        (oracle / "Cargo.toml").write_bytes((root / "Cargo.toml").read_bytes())
        original_driver = driver(root.parent, SOURCE, NAMES)
        clean_driver = driver(root.parent, CLEAN, NAMES)
        observed = {site.lint for site in locations(original_driver)}
        require("all supported exact-name positives", {
            "clippy::default_constructed_unit_structs", "clippy::derivable_impls",
            "clippy::builtin_type_shadow", "clippy::unsafe_removed_from_name",
        }, observed)
        if "clippy::serde_api_misuse" in observed:
            raise ValueError("a local same-named Visitor trait must not satisfy serde identity")
        serde_names = {"clippy::serde_api_misuse"}
        serde_expected = serde_driver(oracle, SERDE_SOURCE)
        if locations(serde_expected) != Counter({
            Finding("clippy::serde_api_misuse", "main.rs", 10, 5, "warning"): 1
        }):
            raise ValueError(("original serde positive", locations(serde_expected)))
        (root / "Cargo.lock").write_bytes((oracle / "Cargo.lock").read_bytes())
        serde_clean_expected = serde_driver(oracle, SERDE_CLEAN)
        require("serde clean visitor negative", Counter(), locations(serde_clean_expected))
        with metadata_only(root):
            serde_allow = SERDE_SOURCE.replace("#![warn(clippy::serde_api_misuse)]", "#![allow(clippy::serde_api_misuse)]", 1)
            serde_deny = SERDE_SOURCE.replace("#![warn(clippy::serde_api_misuse)]", "#![deny(clippy::serde_api_misuse)]", 1)
            serde_allow_expected = serde_driver(oracle, serde_allow)
            serde_deny_expected = serde_driver(oracle, serde_deny)
            require("serde suppression", Counter(), locations(serde_allow_expected))
            if any(site.level != "error" for site in locations(serde_deny_expected)):
                raise ValueError(("serde deny escalation", locations(serde_deny_expected)))
            check(root, serde_allow, serde_names, serde_allow_expected)
            check(root, serde_deny, serde_names, serde_deny_expected)
            for profile in (False, True):
                edits(root, (SERDE_SOURCE, check(root, SERDE_SOURCE, serde_names, serde_expected, clippy=profile)),
                      (SERDE_CLEAN, check(root, SERDE_CLEAN, serde_names, serde_clean_expected, clippy=profile)),
                      clippy=profile)
            allow_source = SOURCE.replace("#![warn(", "#![allow(", 1)
            deny_source = SOURCE.replace("#![warn(", "#![deny(", 1)
            allow_driver = driver(root.parent, allow_source, NAMES)
            deny_driver = driver(root.parent, deny_source, NAMES)
            require("allow suppression", Counter(), locations(allow_driver))
            denied = locations(deny_driver)
            if not denied or any(site.level != "error" for site in denied):
                raise ValueError(("deny escalation", denied))
            check(root, allow_source, NAMES, allow_driver)
            check(root, deny_source, NAMES, deny_driver)
            require("quiet negatives", Counter(), locations(clean_driver))
            for profile in (False, True):
                original = check(root, SOURCE, NAMES, original_driver, clippy=profile)
                changed = check(root, CLEAN, NAMES, clean_driver, clippy=profile)
                edits(root, (SOURCE, original), (CLEAN, changed), clippy=profile)
            print("pinned item contract positives, quiet negatives, both profiles and served reversal")

if __name__ == "__main__":
    main()
