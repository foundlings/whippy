"""Compare original inline manual ilog2 controls with pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import driver, package, require

LINT = "clippy::manual_ilog2"

SOURCE = '''#![warn(clippy::manual_ilog2)]
#![expect(clippy::unnecessary_operation)]
fn f(a: u32, b: u64) {
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    31 - a.leading_zeros();
    a.ilog(2);
    63 - b.leading_zeros();
    let _ = 64 - b.leading_zeros();
    let _ = 31 - (a as i32).leading_zeros();
    let _ = 31_i64 - a.leading_zeros() as i64;
    let _ = a.ilog(3);
    const TWO: u32 = 2;
    let _ = a.ilog(TWO);
    macro_rules! two { () => { 2 }; }
    macro_rules! thirty_one { () => { 31 }; }
    let _ = a.ilog(two!());
    let _ = thirty_one!() - a.leading_zeros();
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    let _ = 0;
    macro_rules! access { ($s:expr) => { $s.inner }; }
    struct S { inner: u32 }
    let x = S { inner: 42 };
    let _ = 31 - access!(x).leading_zeros();
    let _ = access!(x).ilog(2);
}
fn main() {}
'''

DEFAULT = '''fn f(a: u32) {
    let _ = 31 - a.leading_zeros();
    let _ = a.ilog(2);
}
fn main() {}
'''


def main():
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        findings = driver(folder, SOURCE, {LINT})
        require("pinned positive lines", Counter({18: 1, 19: 1, 20: 1, 57: 1, 58: 1}),
                Counter(site.line for (site, _), count in findings.items() for _ in range(count)))
        for changed in (
            SOURCE.replace("31 - a.leading_zeros()", "a.ilog2()", 1),
            SOURCE.replace("a.ilog(2)", "a.ilog2()", 1),
            SOURCE.replace("63 - b.leading_zeros()", "b.ilog2()", 1),
            SOURCE.replace("31 - access!(x).leading_zeros()", "access!(x).ilog2()", 1),
            SOURCE.replace("access!(x).ilog(2)", "access!(x).ilog2()", 1),
        ):
            reversal(LINT, SOURCE, (18, 19, 20, 57, 58), changed,
                     applicability="MachineApplicable")
        require("pinned default silence", Counter(), driver(folder, DEFAULT, {LINT}))


if __name__ == "__main__":
    main()
