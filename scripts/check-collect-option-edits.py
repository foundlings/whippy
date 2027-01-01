"""Compare direct iterator arguments and Option branches with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from project_edits import scan_groups
from rule_controls import Finding, check, driver, edits, package, primary_ranges, require

NEEDLESS_COLLECT = """#![warn(clippy::needless_collect)]
fn first(_: impl IntoIterator<Item = usize>) {}
fn second<I: IntoIterator<Item = usize>>(_: Vec<usize>, _: I) {}
fn third(_: (), _: usize, _: impl IntoIterator<Item = char>) {}
fn concrete(_: Vec<usize>) {}
fn main() {
    Vec::<u8>::new().extend((0..10).collect::<Vec<_>>());
    first((0..10).collect::<Vec<_>>());
    second((0..10).collect::<Vec<_>>(), (0..10).collect::<Vec<_>>());
    third((), 0, ('a'..='z').collect::<Vec<_>>());
    concrete((0..10).collect::<Vec<_>>());
}

struct Fake;
impl Fake {
    fn collect<T: Default>(self) -> T { T::default() }
}
mod shadow {
    trait IntoIterator {}
    impl IntoIterator for Vec<u32> {}
    fn bounded<T: IntoIterator>(_: T) {}
    fn test() { bounded((0..8).collect::<Vec<u32>>()); }
}
fn lookalike() {
    first(Fake.collect::<Vec<usize>>());
}
"""

OPTION_IF_LET_ELSE = """#![warn(clippy::option_if_let_else)]
fn pair(value: Option<&str>) -> (bool, &str) {
    if let Some(inner) = value { (true, inner) } else { (false, "fallback") }
}
fn square(value: Option<u32>) -> u32 {
    if let Some(x) = value {
        let y = x * x;
        y * y
    } else {
        13
    }
}
fn add(value: Option<u32>) -> u32 {
    if let Some(x) = value { x+2 } else { 5 }
}
fn grouped(value: Option<u32>) -> u32 {
    if let Some(x) = value { (x+1)*2 } else { 5 }
}
fn complex(value: Option<(u8, u8)>) -> u8 {
    if let Some((0, y)) = value { y } else { 1 }
}
fn exits(value: Option<u32>) -> u32 {
    if let Some(x) = value { return x; } else { 0 }
}
const fn constant(value: Option<u32>) -> u32 {
    if let Some(x) = value { x * x } else { 0 }
}
fn main() {}

mod custom {
    enum Local { Some(u32), Nothing }
    use Local::Some;
    fn test(v: Local) -> u32 {
        if let Some(x) = v { x * x } else { 10 }
    }
}
fn chain(value: Option<u32>, enabled: bool) -> u32 {
    if enabled { 1 } else if let Some(x) = value { x * x } else { 0 }
}
fn conflict(value: Option<usize>, text: String) -> usize {
    if let Some(x) = value {
        let moved = text;
        moved.len() + x
    } else { text.len() }
}
fn coerce(value: Option<&[u8; 2]>) -> &[u8] {
    if let Some(x) = value { x } else { &[1, 2, 3] }
}
"""


def apply_groups(source, groups, applicability):
    starts = [0]
    for line in source.splitlines(keepends=True):
        starts.append(starts[-1] + len(line))
    replacements = []
    for site, group in groups.elements():
        (path, (line, column), (end_line, end_column), text, kind), = group
        require("edit location and applicability", ("main.rs", site.line, site.column, applicability),
                (path, line, column, kind))
        replacements.append((starts[line - 1] + column - 1,
                             starts[end_line - 1] + end_column - 1, text))
    for start, end, text in sorted(replacements, reverse=True):
        source = source[:start] + text + source[end:]
    return source


def compare(folder, root, source, lint, lines):
    names = {lint}
    ranges, suggestions = Counter(), Counter()
    expected = driver(folder, source, names, primary_ranges=ranges, suggestions=suggestions)
    require("pinned positive lines", Counter(lines),
            Counter(site.line for site, _ in expected.elements()))
    require("one suggestion per diagnosis", len(lines), suggestions.total())
    report = check(root, source, names, expected, messages=True, clippy=True)
    require("complete primary ranges", ranges, primary_ranges(report, names))
    actual = Counter(
        (Finding(lint, row["path"], row["line"], row["column"], row["severity"]), group)
        for row in report["diagnostics"] if row["code"] == lint
        for group in scan_groups(row, lambda path: path)
    )
    require("exact replacements and applicability", suggestions, actual)
    return report, actual


def main():
    for lint, source, lines, kind in (
        ("clippy::needless_collect", NEEDLESS_COLLECT, (7, 8, 9, 10), "MachineApplicable"),
        ("clippy::option_if_let_else", OPTION_IF_LET_ELSE, (3, 6, 14, 17), "MaybeIncorrect"),
    ):
        with TemporaryDirectory(dir="scratch") as directory:
            folder = Path(directory).resolve()
            root = package(folder)
            original, groups = compare(folder, root, source, lint, lines)
            changed = apply_groups(source, groups, kind)
            fixed, _ = compare(folder, root, changed, lint, ())
            edits(root, (source, original), (changed, fixed), clippy=True)


if __name__ == "__main__":
    main()
