"""Compare simple Option match controls and served reversals to pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory


from project_edits import scan_groups
from rule_controls import edits, Finding, check, driver, package, primary_ranges, require

LINT = "clippy::option_if_let_else"
SOURCE = """#![warn(clippy::option_if_let_else)]
fn owned(value: Option<String>) -> usize {
    match value { Some(text) => text.len(), None => 3 }
}
fn borrowed(value: Option<&str>) -> usize {
    match value { Some(text) => text.len(), None => 0 }
}
fn explicit_some() -> u32 {
    match Some(2u32) { Some(value) => value + 1, None => 4 }
}
fn guarded(value: Option<u8>) -> u8 {
    match value { Some(x) if x > 0 => x, _ => 0 }
}
mod custom {
    enum Maybe { Some(u8), None }
    use Maybe::{Some,None};
    fn other(value: Maybe) -> u8 {
        match value { Some(x) => x + 1, None => 0 }
    }
}
fn returning(value: Option<u8>) -> u8 {
    match value { Some(x) => return x, None => 0 }
}
async fn delayed(value: Option<u8>) -> u8 {
    match value { Some(x) => async { x }.await, None => 0 }
}
fn capture(value: Option<u8>, out: &mut u8) -> u8 {
    match value { Some(x) => { *out = x; x }, None => { *out = 0; 0 } }
}
fn results(r: Result<i32, i32>, out: &mut i32) {
    let _ = match r { Ok(v) => v + 2, _ => 3 };
    let _ = match r { Err(_) => 3, Ok(v) => v + 2 };
    let _ = if let Ok(v) = r { v + 2 } else { 3 };
    let _ = match r { Ok(v) if v > 0 => v + 2, _ => 3 };
    let _ = match r { Ok(v) => v + 2, Err(e) => e };
    let _ = match r { Ok(v) => { *out = v; v }, Err(_) => { *out = 0; 0 } };
    let _ = match r { Ok(_) => return, Err(_) => 0 };
}
mod other {
    enum Local { Ok(i32), Err(i32) }
    use Local::{Ok, Err};
    fn run(r: Local) -> i32 { match r { Ok(v) => v + 2, Err(_) => 3 } }
}
fn main() {}
"""


def compare(folder, root, source, expected_lines):
    ranges, suggestions = Counter(), Counter()
    expected = driver(folder, source, {LINT}, primary_ranges=ranges, suggestions=suggestions)
    require("pinned control lines", Counter(expected_lines),
            Counter(site.line for site, _ in expected.elements()))
    require("one fix per diagnostic", len(expected_lines), suggestions.total())
    for _, group in suggestions:
        require("review applicability", ("MaybeIncorrect",), tuple(edit[-1] for edit in group))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    require("primary spans", ranges, primary_ranges(report, {LINT}))
    actual = Counter(
        (Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == LINT
        for group in scan_groups(row, lambda path: path)
    )
    require("replacement and applicability", suggestions, actual)
    return report


def main():
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        first = SOURCE.splitlines().index("fn results(r: Result<i32, i32>, out: &mut i32) {") + 2
        original = compare(folder, root, SOURCE, (3, 6, 9, first, first + 1, first + 2))
        fixed = SOURCE.replace("match value { Some(text) => text.len(), None => 3 }",
                               "value.map_or(3, |text| text.len())").replace(
            "match value { Some(text) => text.len(), None => 0 }", "value.map_or(0, |text| text.len())"
        ).replace("match Some(2u32) { Some(value) => value + 1, None => 4 }",
                  "Some(2u32).map_or(4, |value| value + 1)")
        for branch in (
            "match r { Ok(v) => v + 2, _ => 3 }",
            "match r { Err(_) => 3, Ok(v) => v + 2 }",
            "if let Ok(v) = r { v + 2 } else { 3 }",
        ):
            fixed = fixed.replace(branch, "r.map_or(3, |v| v + 2)", 1)
        clean = compare(folder, root, fixed, ())
        edits(root, (SOURCE, original), (fixed, clean), clippy=True)
    print("Six Option and Result fixes and served reversals matched Clippy.")


if __name__ == "__main__":
    main()
