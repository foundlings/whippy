"""Check moves of owned values and preserve borrowed and live sources."""
from ordered_controls import reversal

LINT = "clippy::redundant_clone"
SOURCE = """#![warn(clippy::redundant_clone)]
use std::ffi::OsString;
use std::path::Path;
struct Custom;
impl Custom { fn clone(&self) -> Self { Self } }
fn main() {
    let text = String::from("first");
    let _a = text.clone();
    let title = String::from("second");
    let _b = title.to_owned();
    let name = String::new();
    let _c = name.to_string();
    let _d = Path::new("base").join("file").to_path_buf();
    let _e = OsString::new().to_os_string();
    let _f = OsString::new().to_owned();
    let _g = ["a", "b"].join("/").to_string();
    let borrowed = &String::new();
    let _owned = borrowed.clone();
    let live = String::new();
    let _copy = live.clone();
    println!("{live}");
    let _custom = Custom.clone();
    let _n = 2u32.clone();
    #[allow(clippy::redundant_clone)]
    let _quiet = String::new().to_owned();
}
"""

if __name__ == "__main__":
    lines = (8, 10, 12, 13, 14, 15, 16)
    changed = SOURCE.replace("text.clone()", "text", 1)
    reversal(LINT, SOURCE, lines, changed, lines[1:], applicability="MachineApplicable")
