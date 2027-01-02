"""Compare forwarded format inputs and served reversals with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::useless_format"
SOURCE = """macro_rules! pass { ($e:expr) => { $e }; }
macro_rules! wrap { ($e:expr) => {{ let _guard = 1; $e }}; }
macro_rules! ignore { ($e:expr) => { () }; }
fn text() -> String { String::new() }
fn number() -> u32 { 4 }
fn main() {
    let _ = pass!(format!("{}", text()));
    let _ = wrap!(format!("{}", text()));
    let _ = pass!(format!("{}", number()));
    let _ = pass!(format!("x{}", text()));
    let _ = ignore!(format!("{}", text()));
}
#[allow(clippy::useless_format)]
fn quiet() { let _ = pass!(format!("{}", text())); }
mod custom {
    macro_rules! format { ($fmt:expr,$x:expr) => { $x }; }
    use super::text; fn f() { let _ = pass!(format!("{}", text())); }
}
"""


if __name__ == "__main__":
    changed = SOURCE.replace('pass!(format!("{}", text()))', 'pass!(format!("{}", number()))', 1)
    reversal(LINT, SOURCE, (7, 8), changed, (8,), applicability="MachineApplicable")
