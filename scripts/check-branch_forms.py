"""Compare branch and block checks with the pinned Clippy driver."""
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
fn condition(flag: bool) { if { let x = flag; x } {} }
fn guard(x: Option<u8>) -> u8 { match x { Some(n) if n == 2 => n, _ => 0 } }
fn empty(flag: bool) { if flag {} }
fn boolean(flag: bool) -> bool { let mut result = false; if flag { result = true; } else { result = false; } result }
fn unit() -> () { () }
fn question() -> Result<(), ()> { return Err(())?; }
fn exchange(mut a: u8, mut b: u8) { let temporary = a; a = b; b = temporary; }
fn scrutinee(flag: bool) { match { flag } { true => (), false => () } }
fn clean(flag: bool) { if flag { work(); } let value = if flag { true } else { false }; let _ = value; }
fn work() {}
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
        clean_expected = driver_2021(folder, CLEAN, NAMES)
        require("plausible clean negatives", {}, locations(clean_expected))
        clean = check(root, CLEAN, NAMES, clean_expected, clippy=clippy)
        edits(root, (SOURCE, original), (CLEAN, clean), clippy=clippy)
        print("profile", "clippy" if clippy else "native", sorted(observed))
