"""Compare empty literal conversions with custom targets and expansion controls."""
from ordered_controls import reversal

LINT = "clippy::manual_string_new"
SOURCE = '''#![warn(clippy::manual_string_new)]
struct Wrapper;
impl From<&str> for Wrapper { fn from(_: &str) -> Self { Wrapper } }
macro_rules! make { () => { "".to_owned() } }
fn main() {
    let _ = "".to_string();
    let _ = r#""#.to_owned();
    let _: String = "".into();
    let _ = String::from("");
    let _ = <String>::from("");
    let _: String = From::from("");
    let _ = String::try_from("").unwrap();
    let _: String = TryFrom::try_from("").expect("valid");
    let _: String = TryFrom::try_from("").unwrap();
    let _: Wrapper = "".into();
    let _: Wrapper = From::from("");
    let _ = Wrapper::try_from("").unwrap();
    let _ = String::try_from("");
    let _ = " ".to_string();
    let _ = String::from("a");
    let _ = make!();
}
'''

if __name__ == "__main__":
    lines = tuple(range(6, 15))
    changed = SOURCE.replace('"".to_string()', 'String::new()', 1)
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="MachineApplicable")
