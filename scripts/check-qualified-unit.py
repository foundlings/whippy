"""Compare default_constructed_unit_structs with the pinned driver before and after an edit."""
from ordered_controls import reversal

LINT = "clippy::default_constructed_unit_structs"
SOURCE = """#[derive(Default)]
struct Marker;
#[derive(Default)]
struct Data(u32);
fn main() {
    let _ = <Marker>::default();
    let _: Marker = <_>::default();
    let _ = <Marker as Default>::default();
    let _ = <Data>::default();
    #[derive(Default)]
    struct Own;
    impl Own { fn default() -> Self { Self } }
    let _ = <Own>::default();
    #[allow(clippy::default_constructed_unit_structs)]
    let _ = <Marker>::default();
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("<Marker>::default()", "Marker")
    reversal(LINT, SOURCE, (6,), changed, applicability=('MachineApplicable', 'MachineApplicable'))
