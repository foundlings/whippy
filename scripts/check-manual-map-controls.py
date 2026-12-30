"""Compare written Option::map controls, including edits, against pinned Clippy."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::manual_map"
SOURCE = """#![warn(clippy::manual_map)]
#![allow(dead_code, unused_variables)]
fn example(opt: Option<i32>, flag: bool) {
    let _ = match opt { Some(x) => Some(x + 2), _ => None }; // hit
    let _ = if let Some(x) = opt { Some(!x) } else { None }; // hit
    let _ = if flag { None } else if let Some(x) = opt { Some(x + 1) } else { None }; // hit
    let _ = match &opt { Some(x) => Some(x * 2), &None => None }; // hit
    let _ = match &opt { &Some(x) => Some(x * 2), None => None }; // hit
    let _ = match Some((1,2)) { Some((a,b)) => Some(a + b), None => None }; // hit
    let _ = match Some([1,2]) { Some([a, ..]) => Some(a), None => None }; // hit
    let _ = match opt { Some(x) => { Some(std::convert::identity(x)) }, None => { None } }; // hit
    let _ = match opt { Some(x) if flag => Some(x + 2), _ => None };
    let _ = match opt { Some(1) => Some(42), _ => None };
    let _ = match opt { Some(x) => Some(if flag { return } else { x }), _ => None };
    let _ = if let Some(x) = opt { let y = x + 1; Some(y) } else { None };
    let _ = if let Some(x) = opt { Some(drop(x)) } else { None };
    let _ = if let Some(_) = opt { Some(42) } else { None };
}
enum Custom { Some(i32), None }
fn custom(v: Custom) {
    use Custom::*;
    let _ = if let Some(x) = v { Some(x + 1) } else { None };
}
fn main() {}
"""


CAPTURES = """#![warn(clippy::manual_map)]
#![allow(dead_code, unused_variables)]
fn examples(value: Option<i32>) {
    let _ = match value { Some(n) => Some(vec![n]), None => None }; // hit
    let _ = match value { Some(n) => Some({ let pair = (n, String::new()); pair.1 }), None => None }; // hit
    let text = Some(String::new());
    let _ = match &text { Some(x) => Some({ if let Some(ref t) = text { (x.clone(), t) } else { panic!() } }), None => None }; // hit
    let _: Option<(String, &str)> = match &text { Some(x) => Some({ if let Some(ref t) = text { (x.clone(), t) } else { panic!() } }), None => None };
    let _ = match &text { Some(x) => Some({ let a = x.clone(); (a, text) }), None => None };
    let mut text = Some(String::new());
    let _ = match &text { Some(x) => Some({ let a = x.clone(); let ref mut t = text; (a, t) }), None => None };
    let _: Option<Vec<&[u8]>> = match value { Some(_) => Some(vec![b"abc"]), None => None };
    let _ = match value { Some(_) => Some(match value { Some(n) => Ok(Box::new(n)), _ => Err(()) }), None => None }; // hit
    let _: Option<Result<Box<dyn std::fmt::Debug>, ()>> = match value { Some(_) => Some(match value { Some(n) => Ok(Box::new(n)), _ => Err(()) }), None => None };
}
fn adjusted(v: &Option<String>) -> Option<(String, &str)> {
    match v { Some(x) => Some({ if let Some(t) = v { (x.clone(), t) } else { panic!() } }), None => None }
}
fn assigned(v: &Option<String>) -> Option<(String, &str)> {
    let output: Option<(String, &str)>;
    output = match v { Some(x) => Some({ if let Some(t) = v { (x.clone(), t) } else { panic!() } }), None => None };
    output
}
fn main() {}
"""


UNSAFE = """#![warn(clippy::manual_map)]
#![allow(dead_code, unused_unsafe)]
unsafe fn extract(x: i32) -> i32 { x + 1 }
fn safe(x: i32) -> i32 { x - 1 }
fn example(value: Option<i32>, flag: bool) {
    unsafe {
        let _ = match value { Some(n) => Some(extract(n)), None => None }; // hit
        let _ = match value { Some(n) => Some(safe(n)), None => None }; // hit
    }
    let _ = match value { Some(n) => unsafe { Some(extract(n)) }, None => None }; // hit
    let _ = match value { Some(n) => Some(unsafe { extract(n) }), None => None }; // hit
    let _ = match value { Some(n) if flag => unsafe { Some(extract(n)) }, _ => None };
    let _ = match value { Some(n) => unsafe { let y = extract(n); Some(y) }, None => None };
    let _ = match value { Some(n) => Some(unsafe { if flag { return } extract(n) }), None => None };
}
fn main() {}
"""


UNIT = """#![allow(dead_code, clippy::unit_arg)]
fn inherited(mut value: Option<String>) {
    match &mut value { Some(s) => Some(s.clear()), None => None };
}
#[allow(clippy::option_map_unit_fn)]
fn scoped(mut value: Option<String>) {
    match &mut value { Some(s) => Some(s.clear()), None => None }; // hit
    #[warn(clippy::option_map_unit_fn)]
    match &mut value { Some(s) => Some(s.clear()), None => None };
    #[deny(clippy::option_map_unit_fn)]
    match &mut value { Some(s) => Some(s.clear()), None => None };
    #[allow(clippy::manual_map)]
    match &mut value { Some(s) => Some(s.clear()), None => None };
    #[deny(clippy::manual_map)]
    match &mut value { Some(s) => Some(s.clear()), None => None }; // hit
}
fn main() {}
"""


def verify(folder, root, source, options=()):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes, options=options)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver controls", marked, Counter(s.line for s in locations(expected).elements()))
    require("machine edits", locations(expected), Counter(site for site, group in fixes.elements()
            if len(group) == 1 and group[0][-1] == "MachineApplicable"))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True, options=options)
    actual = Counter((Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                     for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("map edits", fixes, actual)
    return source, report


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        adjusted = CAPTURES.replace("let _ = match &text", "let _: Option<(String, &str)> = match &text", 1).replace(
            "panic!() } }), None => None }; // hit", "panic!() } }), None => None };")
        edits(root, verify(folder, root, CAPTURES), verify(folder, root, adjusted), clippy=True)
        guarded = UNSAFE.replace("Some(n) => unsafe { Some(extract(n)) }, None => None }; // hit",
                                 "Some(n) if flag => unsafe { Some(extract(n)) }, _ => None };")
        edits(root, verify(folder, root, UNSAFE), verify(folder, root, guarded), clippy=True)
        restored = UNIT.replace("#[warn(clippy::option_map_unit_fn)]", "#[allow(clippy::option_map_unit_fn)]").replace(
            "None => None };\n    #[deny(clippy::option_map_unit_fn)]", "None => None }; // hit\n    #[deny(clippy::option_map_unit_fn)]")
        edits(root, verify(folder, root, UNIT), verify(folder, root, restored), clippy=True)
        cli = UNIT.replace("None => None };", "None => None }; // hit", 1)
        verify(folder, root, cli, ("-Aclippy::option_map_unit_fn", "-Dclippy::manual_map"))
        verify(folder, root, UNIT, ("-Dclippy::option_map_unit_fn", "-Wclippy::manual_map"))
        changed = SOURCE.replace("Some(!x) } else { None }; // hit", "Some(!x) } else { Some(0) };")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)


if __name__ == "__main__":
    main()
