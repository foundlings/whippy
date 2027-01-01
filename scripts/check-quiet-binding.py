"""Compare no_effect_underscore_binding with the pinned driver before and after an edit."""
from ordered_controls import reversal

LINT = "clippy::no_effect_underscore_binding"
SOURCE = """#![warn(clippy::no_effect_underscore_binding)]
struct Pair { x: i32 }
fn work() -> i32 { 1 }
fn main() {
    let _number = 2;
    let _later = || println!("deferred");
    let _pair = Pair { x: 4 };
    let _part = [1, 2, 3][1];
    let _used = 3;
    let _ = _used;
    let _called = work();
    #[allow(clippy::no_effect_underscore_binding)]
    let _ignored = 1;
    struct Guard { n: u8 }
    impl Drop for Guard { fn drop(&mut self) {} }
    let _guard = Guard { n: 0 };
}
async fn job() {
    let _a = 1;
    async { let _b = 2; }.await;
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("let _number", "let number").replace("let _later", "let later").replace("let _pair", "let pair").replace("let _part", "let part").replace("let _a =", "let a =").replace("let _b =", "let b =")
    reversal(LINT, SOURCE, (5, 6, 7, 8, 19, 20), changed, applicability=None)
