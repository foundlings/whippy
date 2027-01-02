"""A method call cannot reference a same-named private free function."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import require
from rule_controls import check, driver, edits, package, primary_ranges

DEAD = "dead_code"
EXPECT = "unfulfilled_lint_expectations"
SOURCE = """
fn first(a: &[u8]) -> Option<&u8> { a.first() }
fn last() {}
fn direct() {}
fn pointer() {}
#[allow(dead_code)]
fn quiet() {}
fn main() {
    let _ = [1].last();
    direct();
    let _ = pointer as fn();
}
"""


def compare(folder, root, source, lines, compiler):
    names = {DEAD, EXPECT} if compiler == "clippy-driver" else {DEAD}
    spans = Counter()
    expected = driver(folder, source, names, compiler=compiler, primary_ranges=spans)
    require("unused function sites", Counter(lines), Counter(
        site.line for site, _ in expected.elements() if site.lint == DEAD))
    if EXPECT in names:
        require("independent expectation", int(source.startswith("#[expect")),
                sum(site.lint == EXPECT for site, _ in expected.elements()))
    report = check(root, source, names, expected, messages=True, clippy=compiler == "clippy-driver")
    require("primary ranges", spans, primary_ranges(report, names))
    return report


with TemporaryDirectory(dir="scratch") as tmp:
    folder = Path(tmp).resolve()
    root = package(folder)
    for compiler in ("rustc", "clippy-driver"):
        for prefix in ("", "#[expect(clippy::indexing_slicing)]"):
            source = prefix + SOURCE
            original = compare(folder, root, source, [2, 3], compiler)
            compare(folder, root, source.replace("fn first(", "fn read_first("), [2, 3], compiler)
            used = source.replace("direct();", "direct(); let _ = first(&[1]);")
            changed = compare(folder, root, used, [3], compiler)
            edits(root, (source, original), (used, changed), clippy=compiler == "clippy-driver")
