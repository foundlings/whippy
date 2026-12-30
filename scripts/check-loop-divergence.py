"""Compare loop exits, iterator reductions and their edits with the pinned driver."""
from collections import Counter
from pathlib import Path
import tempfile

from nagz_differential import Finding
from project_edits import scan_groups
from rule_controls import check, driver, edits, locations, package, require

LINT = "clippy::never_loop"
SOURCE = """#![deny(clippy::never_loop)]
#![allow(unreachable_code, unused, clippy::empty_loop)]
fn stop() -> ! { panic!() }
fn exit() {
    loop { stop(); } // hit
    loop { unimplemented!() } // hit
    loop { panic!("finished"); } // hit
    loop { todo!() }
}
fn nested() {
    'outer: for _ in 0..4 { // hit
        loop { // hit
            println!("done");
            break 'outer;
        }
    }
    loop { loop {} } // hit
}
fn maybe(b: bool) {
    'again: loop {
        loop { if b { continue 'again; } break; } // hit
        return;
    }
    loop { if b { stop(); } }
    loop { let _ = b && stop(); }
    loop { continue; stop(); }
}
fn closure() {
    let finish = || Some(panic!());
    loop { finish().unwrap(); } // hit
    let normal = || Some(1);
    loop { normal().unwrap(); }
}
fn custom() {
    macro_rules! panic { () => { () } }
    loop { panic!(); }
}
struct Local;
impl Local { fn for_each(&self, _: impl Fn(i32)) {} }
fn reduce() {
    (1..4).for_each(|n| { panic!("{n}"); }); // hit
    (1..4).for_each(|_| { return; });
    (1..4).for_each(|n| { let _ = n; });
    Local.for_each(|_| { panic!(); });
}
fn main() {}
"""


def verify(folder, root, source):
    fixes = Counter()
    expected = driver(folder, source, {LINT}, suggestions=fixes)
    marked = Counter(i for i, line in enumerate(source.splitlines(), 1) if line.endswith("// hit"))
    require("driver controls", marked, Counter(s.line for s in locations(expected).elements()))
    report = check(root, source, {LINT}, expected, messages=True, clippy=True)
    actual = Counter((Finding(LINT, row["path"], row["line"], row["column"], row["severity"]), group)
                     for row in report["diagnostics"] if row["code"] == LINT
                     for group in scan_groups(row, lambda name: name))
    require("loop suggestions", fixes, actual)
    return source, report


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        root = package(folder)
        changed = SOURCE.replace("Some(panic!())", "Some(3)").replace("finish().unwrap(); } // hit", "finish().unwrap(); }")
        edits(root, verify(folder, root, SOURCE), verify(folder, root, changed), clippy=True)
