"""Compare branch and block checks with the pinned Clippy driver."""
from collections import Counter
import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from rule_controls import check, edits, locations, package, require
from nagz_differential import Finding

NAMES = {f"clippy::{name}" for name in (
    "blocks_in_conditions", "redundant_guards", "needless_ifs", "needless_bool_assign",
    "unused_unit", "needless_return_with_question_mark", "swap_with_temporary", "block_scrutinee",
)}
SOURCE = r'''#![allow(dead_code)]
#![warn(clippy::blocks_in_conditions, clippy::redundant_guards, clippy::needless_ifs,
clippy::needless_bool_assign, clippy::unused_unit, clippy::needless_return_with_question_mark,
clippy::swap_with_temporary, clippy::block_scrutinee)]
use std::mem::swap;
fn condition(flag: bool) { if { let x = flag; x } {} }
fn guard() -> f64 { match 0.4 { x if x == 3.5 => 1.0, _ => 2.0 } }
fn empty() { if (true) {} work(); }
fn boolean(flag: bool) -> bool { let mut result = false; if flag { result = true; } else { result = false; } result }
fn temp() -> u8 { 1 }
fn exchange(mut x: u8, mut y: u8) { swap(&mut x, &mut y); swap(&mut temp(), &mut x); }
fn unit() -> () {}
async fn async_unit() -> () {}
struct Async;
impl Async { async fn unit(&self) -> () {} }
fn question() -> Result<(), ()> { return Err(())?; Ok(()) }
fn exchange_assign(mut a: u8, mut b: u8) { let temporary = a; a = b; b = temporary; }
fn scrutinee(flag: bool) { match { flag } { true => (), false => () } }
fn clean(flag: bool) { if flag { work(); } let value = if flag { true } else { false }; let _ = value; }
fn work() {}
#[allow(clippy::blocks_in_conditions, clippy::redundant_guards, clippy::needless_ifs, clippy::needless_bool_assign, clippy::unused_unit, clippy::needless_return_with_question_mark, clippy::swap_with_temporary, clippy::block_scrutinee)]
fn suppressed(flag: bool) -> Result<(), ()> {
    if { let result = flag; result } {}
    match 0.1 { value if value == 0.0 => (), _ => () }
    if (true) {}
    work();
    let mut answer = false;
    if flag { answer = true; } else { answer = false; }
    let mut temporary = 0u8;
    swap(&mut temp(), &mut temporary);
    match { flag } { true => (), false => () }
    return Err(())?;
    Ok(())
}
#[allow(clippy::unused_unit)] fn suppressed_unit() -> () {}
#[deny(clippy::needless_ifs)] fn escalated() { if (true) {} work(); }
fn main() {}
''' 
CLEAN = r'''#![allow(dead_code)]
fn clean(flag: bool) { if flag { work(); } let value = if flag { true } else { false }; let _ = value; }
fn work() {}
fn main() {}
'''


def driver_2021(directory, text, names):
    source = directory / "main.rs"
    source.write_text(text)
    process = subprocess.run(
        ["clippy-driver", "--edition=2021", "--emit=metadata", "--error-format=json",
         "--out-dir", directory, source], capture_output=True, cwd=directory,
        env=dict(os.environ, CLIPPY_CONF_DIR=str(directory)))
    findings = Counter()
    for message in map(json.loads, process.stderr.splitlines()):
        code = message["code"]
        if code and code["code"] in names:
            primary, = [span for span in message["spans"] if span["is_primary"]]
            site = Finding(code["code"], "main.rs", primary["line_start"],
                           primary["column_start"], message["level"])
            findings[(site, message["message"])] += 1
        elif message["level"] == "error" and not message["message"].startswith("aborting due to "):
            raise ValueError(message)
    if process.returncode != int(any(site.level == "error" for site, _ in findings)):
        raise ValueError(("driver status", process.returncode))
    return findings

with TemporaryDirectory(dir="scratch") as temporary:
    folder = Path(temporary).resolve()
    root = package(folder)
    manifest = root / "Cargo.toml"
    manifest.write_text(manifest.read_text().replace("edition=\"2024\"", "edition=\"2021\""))
    for clippy in (False, True):
        expected = driver_2021(folder, SOURCE, NAMES)
        observed = {site.lint for site in locations(expected)}
        require("pinned driver has every requested positive", NAMES, observed)
        original = check(root, SOURCE, NAMES, expected, clippy=clippy)
        suppression_start = SOURCE.splitlines().index("fn suppressed(flag: bool) -> Result<(), ()> {")
        allowed_line = SOURCE.splitlines().index("    if (true) {}", suppression_start) + 1
        if any(site.line == allowed_line and site.lint == "clippy::needless_ifs" for site in locations(expected)):
            raise ValueError("allow suppression failed")
        escalated = [site for site in locations(expected) if site.lint == "clippy::needless_ifs" and site.level == "error"]
        if len(escalated) != 1:
            raise ValueError(("deny escalation", escalated))
        clean_expected = driver_2021(folder, CLEAN, NAMES)
        require("plausible clean negatives", {}, locations(clean_expected))
        clean = check(root, CLEAN, NAMES, clean_expected, clippy=clippy)
        edits(root, (SOURCE, original), (CLEAN, clean), clippy=clippy)
        print("profile", "clippy" if clippy else "native", sorted(observed))
