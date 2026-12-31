"""Check original never-returning calls and an ordinary short-circuit near miss."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

lint = "clippy::diverging_sub_expression"
source = """#![allow(clippy::short_circuit_statement, clippy::unnecessary_operation)]
#![warn(clippy::diverging_sub_expression)]
fn exit_path() -> ! { loop { std::thread::park(); } }
fn ready() -> bool { true }
struct Request;
impl Request {
    fn abort(&self) -> ! { exit_path() }
    fn complete(&self) -> bool { ready() }
}
fn main() {
    let ready_flag = std::env::args_os().len() > 1;
    let request = Request;
    ready_flag || exit_path();
    ready_flag && request.abort();
    ready_flag || ready();
    ready_flag && request.complete();
    let pointer: fn() -> ! = exit_path;
    let closure = || -> ! { exit_path() };
    ready_flag || pointer();
    ready_flag || closure();
    ready_flag || return;
}
"""
with TemporaryDirectory(dir="scratch") as tmp:
    folder = Path(tmp).resolve()
    root = package(folder)
    for level in ("warn", "deny"):
        text = source.replace("#![warn(", f"#![{level}(")
        expected = driver(folder, text, {lint})
        actual = Counter((site.line, site.column) for site in locations(expected).elements())
        require("independent diverging call starts", Counter({(13, 19): 1, (14, 19): 1, (19, 19): 1, (21, 19): 1}), actual)
        for clippy in (False, True):
            check(root, text, {lint}, expected, clippy=clippy)
        print(level, actual, flush=True)

    suppressed = source.replace("#![warn(clippy::diverging_sub_expression)]",
                                "#![allow(clippy::diverging_sub_expression)]")
    muted = driver(folder, suppressed, {lint})
    require("allow", Counter(), locations(muted))
    changed = source.replace("ready_flag || exit_path();", "ready_flag || ready();")
    for clippy in (False, True):
        check(root, suppressed, {lint}, muted, clippy=clippy)
        reports = []
        for text in (source, changed, source):
            pinned = driver(folder, text, {lint})
            reports.append((text, check(root, text, {lint}, pinned, clippy=clippy)))
        edits(root, *reports, clippy=clippy)
print("Pinned short-circuit calls and served reversals matched.")
