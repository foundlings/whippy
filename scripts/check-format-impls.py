"""Pin independent controls for formatting implementation and argument checks."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from rule_controls import Finding, check, edits, locations, package, require

NAMES = [
    "clippy::recursive_format_impl",
    "clippy::inherent_to_string_shadow_display",
    "clippy::print_in_format_impl",
    "clippy::inherent_to_string",
    "clippy::useless_borrows_in_formatting",
    "clippy::to_string_in_format_args",
    "clippy::uninlined_format_args",
]

SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::recursive_format_impl, clippy::inherent_to_string_shadow_display,
    clippy::print_in_format_impl, clippy::inherent_to_string,
    clippy::useless_borrows_in_formatting, clippy::to_string_in_format_args,
    clippy::uninlined_format_args)]
use std::fmt::{self, Display, Formatter};
struct Shown;
impl Shown { fn to_string(&self) -> String { String::new() } }
impl Display for Shown {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        println!("shown");
        println!("{}", self.to_string());
        println!("{}", &self);
        Ok(())
    }
}
struct Recursive;
impl Display for Recursive {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        println!("{}", self.to_string());
        Ok(())
    }
}
struct Plain;
#[deny(clippy::inherent_to_string)]
impl Plain { fn to_string(&self) -> String { String::new() } }
fn values(value: String, count: usize) {
    println!("{}", value.to_string());
    println!("{}", &count);
    println!("{count}", count = count);
    println!("{value}", value = value);
}
struct Wrapper(u32);
impl std::ops::Deref for Wrapper {
    type Target = u32;
    fn deref(&self) -> &u32 { &self.0 }
}
fn adjusted(wrapper: &Wrapper, text: &str) {
    println!("{}", Wrapper(0).to_string());
    println!("{}", wrapper.to_string());
    println!("{}", text[..].to_string());
}
struct Suppressed;
impl Display for Suppressed {
    #[allow(clippy::print_in_format_impl)]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { println!("suppressed"); Ok(()) }
}
fn main() {}
'''

NEGATIVE = r'''#![allow(dead_code)]
#![warn(clippy::recursive_format_impl, clippy::inherent_to_string_shadow_display,
    clippy::print_in_format_impl, clippy::inherent_to_string,
    clippy::useless_borrows_in_formatting, clippy::to_string_in_format_args,
    clippy::uninlined_format_args)]
use std::fmt::{self, Display, Formatter};
struct WrongReturn;
impl WrongReturn { fn to_string(&self) -> u8 { 1 } }
trait CustomToString { fn to_string(&self) -> String; }
struct TraitMethod;
impl CustomToString for TraitMethod {
    fn to_string(&self) -> String { String::new() }
}
struct Custom;
impl Custom { #[allow(clippy::inherent_to_string)] fn to_string(&self) -> String { String::new() } }
impl Custom { fn print(&self) {} }
struct Fields(u8);
impl Display for Fields {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { Ok(()) }
}
fn quiet(value: String, custom: Custom, fields: Fields, trait_method: TraitMethod) {
    let _ = value.to_string();
    custom.print();
    println!("{}", custom.to_string());
    let _ = trait_method.to_string();
    let _ = format!("{}", fields.0);
    println!("{value}");
    println!("{:?}", None::<()>);
}
#[clippy::msrv = "1.57"]
fn old_format(value: usize) { println!("{}", value); }
fn main() {}
'''


def original_driver(folder, text):
    source = folder / "main.rs"
    source.write_text(text)
    process = subprocess.run(
        ["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
         "--out-dir", folder, source], capture_output=True, timeout=180,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(folder)))
    findings = Counter()
    for line in process.stderr.splitlines():
        message = json.loads(line)
        code = message.get("code")
        if code is None or code["code"] not in NAMES:
            if message.get("level") == "error" and not message.get("message", "").startswith("aborting due to "):
                raise ValueError(message)
            continue
        primary, = (span for span in message["spans"] if span["is_primary"])
        if Path(primary["file_name"]) != source:
            primary = primary.get("expansion", {}).get("span", primary)
        if Path(primary["file_name"]) != source:
            raise ValueError((code, primary))
        site = Finding(code["code"], "main.rs", primary["line_start"],
                       primary["column_start"], message["level"])
        findings[(site, message["message"])] += 1
    if process.returncode != int(any(site.level == "error" for site, _ in findings)):
        raise ValueError(("driver status", process.returncode, process.stderr.decode()))
    return findings

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    folder = Path(directory).resolve()
    root = package(folder)
    observed = original_driver(folder, SOURCE)
    expected_names = {site.lint for site, _ in observed}
    require("all seven Clippy positives", set(NAMES), expected_names)
    expected_counts = Counter({
        "clippy::recursive_format_impl": 2,
        "clippy::inherent_to_string_shadow_display": 1,
        "clippy::print_in_format_impl": 4,
        "clippy::inherent_to_string": 1,
        "clippy::useless_borrows_in_formatting": 2,
        "clippy::to_string_in_format_args": 5,
        "clippy::uninlined_format_args": 2,
    })
    actual_counts = Counter()
    for (site, _), count in observed.items():
        actual_counts[site.lint] += count
    print("pinned formatting controls", observed)
    require("exact per-lint multiplicity", expected_counts, actual_counts)
    expected_levels = Counter({(name, "warning"): count for name, count in expected_counts.items()})
    expected_levels[("clippy::inherent_to_string", "warning")] -= 1
    expected_levels[("clippy::inherent_to_string", "error")] += 1
    actual_levels = Counter()
    for (site, _), count in observed.items():
        actual_levels[(site.lint, site.level)] += count
    require("exact levels, including deny escalation", expected_levels, actual_levels)
    require("independent driver replay", observed, original_driver(folder, SOURCE))
    quiet = original_driver(folder, NEGATIVE)
    require("independent quiet negatives", Counter(), quiet)
    original = check(root, SOURCE, NAMES, observed)
    changed_source = SOURCE.replace('println!("{count}", count = count);', 'println!("{count}");')
    changed_expected = original_driver(folder, changed_source)
    changed = check(root, changed_source, NAMES, changed_expected)
    edits(root, (SOURCE, original), (changed_source, changed))
    reported = Counter(
        Finding(d["code"], d["path"], d["line"], d["column"], d["severity"])
        for d in original["diagnostics"] if d["code"] in NAMES
    )
    require("Whippy matches pinned controls", locations(observed), reported)
    check(root, NEGATIVE, NAMES, quiet)
    print("all formatting sites, levels, quiet controls and served edits matched")
