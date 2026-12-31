"""Compare standard integer conversion forms through an inferred target edit."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, package, require

LINT = "clippy::unnecessary_fallible_conversions"
MESSAGE = "use of a fallible conversion when an infallible one could be used"
SOURCE = """#![warn(clippy::unnecessary_fallible_conversions)]
struct Local;
impl Local {
    fn try_into(self) -> Result<u64, ()> { Ok(42) }
}
fn cases(s: i16, u: u16) {
    let _: i64 = s.try_into().unwrap();
    let _: u32 = u.try_into().expect("fits");
    let _: i32 = u16::try_into(u).unwrap();
    let _: i32 = i16::try_into(s).expect("wider");
    let _ = <i32 as TryFrom<u16>>::try_from(u).unwrap();
    let _ = <i64 as TryFrom<i16>>::try_from(s).expect("fits");
    let _: u64 = <u16 as TryInto<_>>::try_into(u).unwrap();
    let _: i64 = <i16 as TryInto<_>>::try_into(s).expect("fits");
    let _ = i64::try_from(s).unwrap();
    let _: i16 = s.try_into().unwrap();
    let _: u8 = u.try_into().unwrap();
    let _: u32 = s.try_into().unwrap();
    let _: u64 = Local.try_into().unwrap();
}
fn main() {}
"""
EDIT = SOURCE.replace("let _: i64 = s.", "let _: i8 = s.")


def reference(directory, text):
    expected = Counter()
    for line in range(7 if text == SOURCE else 8, 16):
        row = text.splitlines()[line - 1]
        start = row.index("try_into") if line in (7, 8) else row.index("= ") + 2
        expected[Finding(LINT, "main.rs", line, start + 1, "warning"), MESSAGE] += 1
    result = driver(directory, text, (LINT,))
    require("integer widening and conversion identity", expected, result)
    return result


def main():
    with tempfile.TemporaryDirectory(dir="scratch") as temp:
        directory = Path(temp).resolve()
        root = package(directory)
        before, after = (reference(directory, text) for text in (SOURCE, EDIT))
        for profile in (False, True):
            original = check(root, SOURCE, (LINT,), before, messages=True, clippy=profile)
            changed = check(root, EDIT, (LINT,), after, messages=True, clippy=profile)
            edits(root, (SOURCE, original), (EDIT, changed), clippy=profile)
    print("Integer widening controls and both served reversals matched")


if __name__ == "__main__":
    main()
