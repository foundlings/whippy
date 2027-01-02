"""Compare redundant owned conversions on borrowed temporaries."""
from ordered_controls import reversal

LINT = "clippy::redundant_clone"
SOURCE = """#![warn(clippy::redundant_clone)]
use std::ffi::{CStr, CString, OsStr, OsString};
use std::path::{Path, PathBuf};
fn c(_: &CStr) {}
fn os(_: &OsStr) {}
fn path(_: &Path) {}
fn text(_: &str) {}
fn slice<T>(_: &[T]) {}
fn main() {
    c(&CString::from_vec_with_nul(vec![0]).unwrap().to_owned());
    os(&OsString::from("abc").to_os_string());
    path(&PathBuf::from("abc").to_path_buf());
    text(&String::from("abc").to_string());
    slice(&[String::from("abc")].to_owned());
    text(&"abc".to_string());
    let owned = String::from("abc"); take(owned.to_string()); text(&owned);
    text(&Fake.to_string());
}
struct Fake;
impl Fake { fn to_string(&self) -> String { String::new() } }
fn take(_: String) {}
#[allow(clippy::redundant_clone)]
fn quiet() { text(&String::from("abc").to_string()); }
"""


if __name__ == "__main__":
    default = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (10, 11, 12, 13, 14), default, applicability="MachineApplicable")
