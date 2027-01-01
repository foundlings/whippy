"""Compare borrowed Option comparisons and predicate replacements."""
from ordered_controls import reversal

LINT = "clippy::partialeq_to_none"
SOURCE = """fn test(x: &&Option<u8>, y: &Option<u8>) {
    let _ = x == &&None;
    let _ = &&None != x;
    let _ = &None != *x;
    let _ = y == &None;
    let _ = y < &None;
    #[allow(clippy::partialeq_to_none)]
    let _ = x == &&None;
}
#[allow(non_snake_case, bindings_with_variant_name)]
fn shadow(y: Option<u8>) { const None: Option<u8> = Some(1); let _ = y == None; }
struct Other;
impl PartialEq<Option<u8>> for Other {
    fn eq(&self, _: &Option<u8>) -> bool { false }
}
fn main() { let _ = Other == None; }
"""

if __name__ == "__main__":
    changed = SOURCE.replace("x == &&None", "x.is_none()", 1)
    reversal(LINT, SOURCE, (2, 3, 4, 5), changed, (3, 4, 5), applicability="MachineApplicable")
