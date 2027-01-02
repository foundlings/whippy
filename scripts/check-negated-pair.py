"""Compare nonminimal_bool with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::nonminimal_bool"
SOURCE = """#![warn(clippy::nonminimal_bool)]
fn check(a:Option<u32>, c:bool) {
    let _ = !(a.is_some() && !c);
    let _ = !(a.is_some() || !c);
    let _ = a.is_some() && !c;
}
struct Local;
impl Local { fn is_some(&self)->bool { true } }
fn custom(a:Local, c:bool) { let _ = !(a.is_some() && !c); }
fn main() {}
"""


if __name__ == "__main__":
    quiet = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (3, 4, 9), quiet, applicability="Unspecified")
