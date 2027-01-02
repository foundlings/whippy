"""Compare single_call_fn with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::single_call_fn"
SOURCE = """#![warn(clippy::single_call_fn)]
fn direct() {}
// This comment is outside the function span.
fn captured() {}
fn nested() {}
fn twice() {}
fn unused() {}
pub fn exported() {}
trait Job { fn run() {} fn required(&self); }
fn invoke<T: Job>(v: T) {
    struct Local;
    impl Local { fn work() {} }
    T::run();
    Local::work();
    v.required();
}
fn main() {
    direct();
    let f = captured;
    f();
    let _ = || nested();
    twice();
    twice();
    exported();
}
"""


if __name__ == "__main__":
    quiet = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (2, 4, 5, 9, 12), quiet, applicability=None)
    second_use = SOURCE.replace("    direct();", "    direct(); direct();")
    reversal(LINT, SOURCE, (2, 4, 5, 9, 12), second_use, (4, 5, 9, 12))
