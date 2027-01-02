"""Compare panic diagnostics before and after editing macro calls."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::panic"
SOURCE = """#![warn(clippy::panic)]
const fn check(flag: bool) {
    if flag { panic!(); }
    if flag { core::panic!("stop"); }
    if flag { panic!("{}", "world"); }
}
#[deny(clippy::panic)]
const fn qualified() { std::panic!("failure") }
const _: () = if false { panic!() };
static VALUE: () = if false { panic!("static") };
const fn nested() { const { if false { panic!("const") } } }
#[allow(clippy::panic)]
const fn suppressed() { panic!() }
const fn custom() {
    macro_rules! panic { () => { () } }
    panic!();
}
fn main() {}
"""
NESTED = """#![warn(clippy::panic)]
const _: () = {
    fn in_item() { panic!("runtime"); }
    const fn in_const() { panic!("callable"); }
    let _closure = || panic!("deferred");
    if false { panic!("constant"); }
};
const fn with_nested() {
    const _: () = if false { panic!("item"); };
    let _ = const { if false { panic!("constant"); } };
    let _closure = || panic!("closure");
}
fn main() {}
"""
EDITED = SOURCE.replace('if flag { panic!(); }', 'const { if false { panic!(); } }')
REPAIRED = EDITED.replace('core::panic!("stop");', '()').replace('panic!("{}", "world");', '()')
REPAIRED = REPAIRED.replace('std::panic!("failure")', '()')


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (3, 4, 5, 8), companions=0,
                             applicability=None, clippy=profile)
            after = compare(folder, root, LINT, EDITED, (4, 5, 8), companions=0,
                            applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
            repaired = compare(folder, root, LINT, REPAIRED, (), companions=0,
                               applicability=None, clippy=profile)
            edits(root, (SOURCE, before), (REPAIRED, repaired), clippy=profile)
            compare(folder, root, LINT, NESTED, (3, 4, 5, 11), companions=0,
                    applicability=None, clippy=profile)
