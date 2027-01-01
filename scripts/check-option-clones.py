"""Compare clone edits on shared and mutable Option views."""
from ordered_controls import reversal

LINT = "clippy::option_as_ref_cloned"
SOURCE = """#![warn(clippy::option_as_ref_cloned)]
struct Other;
impl Other { fn as_ref(&self) -> Option<&String> { None } }
fn check(mut x: Option<String>, r: &Option<String>) {
    let _ = x.as_ref().cloned();
    let _ = x.as_mut().cloned();
    let _ = r.as_ref().cloned();
    let _ = x.as_ref() . cloned();
    let _ = Other.as_ref().cloned();
    let _ = Some(4).as_ref().copied();
    #[allow(clippy::option_as_ref_cloned)]
    let _ = x.as_ref().cloned();
}
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("x.as_ref().cloned()", "x.clone()", 1)
    reversal(LINT, SOURCE, (5, 6, 7, 8), changed, (6, 7, 8), applicability="MachineApplicable")
