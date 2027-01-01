"""Check omitted methods with overlapping primary ranges and scoped MSRV."""
from ordered_controls import reversal

LINT = "clippy::missing_trait_methods"
SOURCE = """#![warn(clippy::missing_trait_methods)]
#![allow(clippy::derive_ord_xor_partial_ord)] trait Shape { fn size(); fn width() {} fn height() {} }
struct Boxed;
impl Shape for Boxed { fn size() {} }
struct Complete;
impl Shape for Complete { fn size() {} fn width() {} fn height() {} }
trait Required { fn read(); }
impl Required for Complete { fn read() {} }
#[allow(clippy::missing_trait_methods)]
impl PartialEq for Boxed { fn eq(&self, _: &Self) -> bool { true } }
#[derive(PartialEq, Eq, PartialOrd)]
struct Early;
#[clippy::msrv = "1.20.0"]
impl Ord for Early { fn cmp(&self, _: &Self) -> std::cmp::Ordering { std::cmp::Ordering::Equal } }
#[derive(PartialEq, Eq, PartialOrd)]
struct Later;
#[clippy::msrv = "1.21.0"]
impl Ord for Later { fn cmp(&self, _: &Self) -> std::cmp::Ordering { std::cmp::Ordering::Equal } }
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("Boxed { fn size()", "Boxed { fn width() {} fn size()")
    reversal(LINT, SOURCE, (4, 4, 18, 18), changed, (4, 18, 18))
