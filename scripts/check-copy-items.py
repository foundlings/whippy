"""Check Copy obligations and independent Option and Iterator MSRVs."""
from ordered_controls import reversal

LINT = "clippy::cloned_instead_of_copied"
SOURCE = """#![warn(clippy::cloned_instead_of_copied)]
#[derive(Clone, Copy)] struct Token(u8);
struct Custom;
impl Custom { fn cloned(self) -> Self { self } }
fn check(values: &[Token], value: Option<&Token>, texts: &[String]) {
    let _ = values.iter().cloned();
    let _ = value.cloned();
    let _ = Box::new(values.iter()).cloned();
    let _ = Box::new(value).cloned();
    let _ = texts.iter().cloned();
    let _ = texts.first().cloned();
    let _ = Custom.cloned();
}
#[clippy::msrv = "1.34"]
fn old(v: &[u16]) { let _ = v.first().cloned(); }
#[clippy::msrv = "1.35"]
fn middle(v: &[u16]) {
    let _ = v.first().cloned();
    let _ = v.iter().cloned();
}
#[clippy::msrv = "1.36"]
fn recent(v: &[u16]) { let _ = v.iter().cloned(); }
fn main() {}
"""

if __name__ == "__main__":
    lines = (6, 7, 8, 9, 18, 22)
    changed = SOURCE.replace("values.iter().cloned()", "values.iter().copied()", 1)
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="MachineApplicable")
