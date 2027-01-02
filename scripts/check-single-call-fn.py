"""Compare single_call_fn with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::single_call_fn"
SOURCE = """#![warn(clippy::single_call_fn)]
fn direct() {}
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
    reversal(LINT, SOURCE, (2, 3, 4, 8, 11), quiet, applicability=None)
