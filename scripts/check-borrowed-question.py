"""Compare borrowed Option rewrites and edit applicability with Clippy."""
from collections import Counter
import json
from pathlib import Path
import re
import sys
import tempfile

from clippy_tree import CACHE
from nagz_differential import Finding
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::question_mark"
SOURCE = """#![allow(dead_code, unused_variables, unused_mut)]
struct Boxed(String);
struct Fields { value: Option<String> }
fn inspect(f: &mut Fields, mut w: Option<Boxed>, n: Option<Option<String>>) -> Option<()> {
    let Some(ref a) = f.value else { return None; }; // hit
    let Some(ref mut b) = f.value else { return None; }; // hit
    let Some(ref c @ ref d) = f.value else { return None; }; // hit
    let Some(ref e @ Boxed(_)) = w else { return None; }; // hit
    let Some(ref mut g @ Boxed(_)) = w else { return None; }; // hit
    let Some(ref h @ Some(_)) = n else { return None; };
    let Some(ref i) = f.value else { return Some(()); };
    let Some(ref j) = f.value else { println!("missing"); return None; };
    Some(())
}
enum Local { Some(String), Empty }
fn custom(x: Local) -> Option<()> {
    let Local::Some(ref a) = x else { return None; };
    Some(())
}
fn main() {}
"""


def verify(folder, root, source):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver controls", marked, Counter(s.line for s in locations(expected).elements()))
    require("borrowed edits", locations(expected), Counter(site for site, group in fixes.elements()
            if len(group) == 1 and group[0][-1] == "MaybeIncorrect"))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    actual = Counter((Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                     for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("borrowed edits", fixes, actual)
    return source, report


TARGETS = {"ui/question_mark.rs": {477, 487, 497, 501, 505}}


def pinned(report, level):
    for path, lines in TARGETS.items():
        fixture = CACHE / path
        original = fixture.read_text().splitlines()
        fixed = fixture.with_suffix(".fixed").read_text().splitlines()
        messages = {int(n): msg for msg, n in re.findall(
            r"^error: (.+)\n +--> tests/ui/question_mark.rs:(\d+):5", fixture.with_suffix(".stderr").read_text(), re.M)}
        expected = Counter()
        for line in lines:
            replacement, = [s.strip() for s in fixed if s.strip().startswith("let ") and
                            s.strip().split(" = ")[0] == {477: "let x", 487: "let x", 497: "let x @ y",
                            501: "let x @ &WrapperStructWithString(_)",
                            505: "let x @ &mut WrapperStructWithString(_)"}[line] and
                            s.endswith(".as_mut()?;" if "ref mut" in original[line - 1] else ".as_ref()?;")]
            expected[(line, 5, messages[line], level, ((path, (line, 5), (line + 2, len(original[line + 1]) + 1),
                                                       replacement, "MaybeIncorrect"),))] += 1
        actual = Counter()
        for row in report["diagnostics"]:
            if row["code"] == LINT and row["path"] == path and row["line"] in lines:
                group, = scan_groups(row, lambda name: name)
                actual[(row["line"], row["column"], row["message"], row["severity"], group)] += 1
        require(path, expected, actual)


if __name__ == "__main__":
    if len(sys.argv) > 1:
        pinned(json.loads(Path(sys.argv[1]).read_bytes()), sys.argv[2])
        sys.exit(0)
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        changed = SOURCE.replace("ref a) = f.value", "ref mut a) = f.value")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
