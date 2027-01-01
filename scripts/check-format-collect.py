"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::format_collect"
SOURCE = """#![warn(clippy::format_collect)]
fn strings(slice: &[u16]) {
    let _: String = slice.iter().map(|n| format!("{n}")).collect();
    let _ = slice.iter().map(|n| {{ format!("{n:x}") }}).collect::<String>();
    let _: String = (0..7).map(|v| { let n = v * 2; format!("{n}") }).collect();
    let _: Vec<_> = slice.iter().map(|n| format!("{n}")).collect();
    let _: String = slice.iter().map(|n| n.to_string()).collect();
    macro_rules! format { () => { String::new() }; }
    let _: String = slice.iter().map(|_| format!()).collect();
}
#[allow(clippy::format_collect)]
fn quiet() -> String { (0..2).map(|n| format!("{n}")).collect() }
macro_rules! render { ($v:expr) => { format!("{}", $v) }; }
fn wrapped() -> String { (0..2).map(|n| render!(n)).collect() }
fn direct() -> String { (0..2).map(|n| std::format!("{n}")).collect() }
fn main() {}
"""



def main():
    changed = SOURCE.replace('format!("{n}")', 'n.to_string()', 1)
    reversal(LINT, SOURCE, (3, 4, 5, 15), changed, (4, 5, 15))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
