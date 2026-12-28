"""Compare written Option and Result extraction against the pinned Clippy driver."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package

SOURCE = """#![allow(dead_code, unused_must_use)]
#![warn(clippy::option_env_unwrap)]

struct Custom;
impl Custom {
    fn unwrap(self) -> u8 { 0 }
    fn is_none(&self) -> bool { true }
    fn ok(self) -> Option<u8> { Some(1) }
    fn err(self) -> Option<u8> { Some(2) }
    fn unwrap_or(self, _: u8) -> u8 { 0 }
}

struct NoDebug;

#[derive(Clone, Copy, Debug)]
struct DebugValue(u8);

fn literal(input: Option<u8>) {
    let _ = Some(3_u8).unwrap(); // unnecessary_literal_unwrap
    let _ = Some(4_u8).expect("missing"); // unnecessary_literal_unwrap
    let _ = core::option::Option::<u8>::None.expect("missing"); // unnecessary_literal_unwrap
    let _ = Ok::<u8, ()>(4).unwrap_err(); // unnecessary_literal_unwrap
    let _ = Err::<(), u8>(4).expect_err("missing"); // unnecessary_literal_unwrap
    let _ = Err::<u8, ()>(()).unwrap(); // unnecessary_literal_unwrap
    let _ = Some(1_u8).unwrap_or(2); // unnecessary_literal_unwrap
    let _ = None::<u8>.unwrap_or_default(); // unnecessary_literal_unwrap
    let _ = input.unwrap();
    let _ = input.expect("missing");
    let _ = input.unwrap_or(7);
}

fn guarded(opt: Option<u8>, res: Result<u8, ()>, mut changed: Option<u8>) {
    if opt.is_none() {
        let _ = opt.unwrap(); // panicking_unwrap error
    }
    if opt.is_some() {
        let _ = opt.expect("present");
    } else {
        let _ = opt.expect("missing"); // panicking_unwrap error
    }
    if res.is_ok() {
        let _ = res.unwrap_err(); // panicking_unwrap error
    } else {
        let _ = res.unwrap(); // panicking_unwrap error
    }
    if changed.is_none() {
        changed = Some(0);
        let _ = changed.unwrap();
    }
    if opt.is_none() {
        let opt = Some(2_u8);
        let _ = opt.unwrap(); // unnecessary_literal_unwrap
    }
}

fn env() {
    let _ = option_env!("WHIPPY_CONTROL_MISSING").unwrap(); // option_env_unwrap
    let _ = option_env!("PATH").expect("missing"); // option_env_unwrap
    let _ = option_env!("PATH").unwrap_or("missing");
    macro_rules! custom_env { ($name:literal) => { Some($name) } }
    let _ = custom_env!("PATH").unwrap();
}

fn chain(ok: Result<u8, DebugValue>, err: Result<DebugValue, u8>,
         nondebug: Result<u8, NoDebug>, nondebug_value: Result<NoDebug, u8>) {
    let _ = ok.ok().expect("missing"); // ok_expect
    let _ = err.err().expect("missing"); // err_expect
    let _ = nondebug.ok().expect("missing");
    let _ = nondebug_value.err().expect("missing");
    let _ = ok.ok().unwrap();
    let _ = Custom.ok().expect("missing");
    let _ = Custom.err().expect("missing");
}

fn fallback(input: Option<u8>, result: Result<u8, ()>) {
    let _ = input.unwrap_or(u8::default()); // unwrap_or_default
    let _ = input.unwrap_or_else(Default::default); // unwrap_or_default
    let _ = result.unwrap_or(u8::default()); // unwrap_or_default
    let _ = input.unwrap_or_else(|| 6);
    let _ = Custom.unwrap_or(u8::default());
    struct Pretend;
    impl Pretend { fn default() -> Self { Self } }
    fn custom(value: Option<Pretend>) {
        let _ = value.unwrap_or_else(Pretend::default);
    }
}

#[allow(clippy::unnecessary_literal_unwrap, clippy::panicking_unwrap,
        clippy::option_env_unwrap, clippy::ok_expect, clippy::err_expect,
        clippy::unwrap_or_default)]
fn suppressed(opt: Option<u8>, res: Result<u8, ()>) {
    let _ = Some(9_u8).unwrap();
    if opt.is_none() { let _ = opt.unwrap(); }
    let _ = option_env!("PATH").unwrap();
    let _ = res.ok().expect("missing");
    let _ = res.err().expect("missing");
    let _ = opt.unwrap_or(u8::default());
}

#[deny(clippy::ok_expect)]
fn escalated(res: Result<u8, ()>) {
    let _ = res.ok().expect("missing"); // ok_expect error
}

fn main() {
    if Custom.is_none() { let _ = Custom.unwrap(); }
}
"""


def oracle(source):
    expected = Counter()
    for line, text in enumerate(source.splitlines(), 1):
        code, marker, detail = text.partition(" // ")
        if marker:
            lint, _, level = detail.partition(" ")
            column = code.index(" = ") + 4
            if lint == "err_expect":
                column = code.index("err()") + 1
            if lint == "unwrap_or_default":
                column = code.index("unwrap_or") + 1
            expected[(f"clippy::{lint}", line, column, level or "warning")] += 1
    return expected


with TemporaryDirectory() as directory:
    directory = Path(directory)
    root = package(directory)
    original = oracle(SOURCE)
    names = {site[0] for site in original}
    assert len(names) == 6, names
    changed_source = SOURCE.replace("Some(3_u8).unwrap(); // unnecessary_literal_unwrap",
                                    "input.unwrap();")
    changed_source = changed_source.replace("opt.is_none() {\n        let _ = opt.unwrap(); // panicking_unwrap error",
                                            "opt.is_some() {\n        let _ = opt.unwrap();")
    clean = []
    for source in (SOURCE, changed_source):
        expected = driver(directory, source, names)
        actual = Counter((s.lint, s.line, s.column, s.level) for s in locations(expected).elements())
        assert actual == oracle(source), {"missing": oracle(source) - actual,
                                          "extra": actual - oracle(source)}
        clean.append((source, check(root, source, names, expected)))
        check(root, source, names, expected, clippy=True)
    edits(root, *clean)
    print(f"{sum(original.values())} original primary sites across {len(names)} lint checks")
