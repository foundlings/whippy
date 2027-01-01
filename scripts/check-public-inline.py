"""Check exported functions, provided methods and implementation owners."""
from ordered_controls import reversal

LINT = "clippy::missing_inline_in_public_items"
SOURCE = """#![warn(clippy::missing_inline_in_public_items)]
pub fn entry() {}
pub struct Public;
pub trait Api {
    fn required();
    fn defaulted() {}
}
impl Api for Public {
    fn required() {}
}
impl Public {
    pub fn visible() {}
    fn private() {}
}
struct Hidden;
impl Hidden { pub fn hidden() {} }
impl Api for Hidden { fn required() {} }
#[inline(always)]
pub fn fast() {}
#[inline(never)]
pub fn slow() {}
#[unsafe(no_mangle)]
pub extern "C" fn external() {}
#[allow(clippy::missing_inline_in_public_items)]
pub fn quiet() {}
trait Internal { fn hidden(); }
impl Internal for Public { fn hidden() {} }
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("pub fn entry", "fn entry")
    reversal(LINT, SOURCE, (2, 6, 9, 12), changed, (6, 9, 12))

    # Inspect the target offline without loading or executing its procedural macros.
    from collections import Counter
    from pathlib import Path
    from tempfile import TemporaryDirectory
    from rule_controls import check, package

    with TemporaryDirectory(dir="scratch") as directory:
        root = package(Path(directory).resolve())
        manifest = root / "Cargo.toml"
        manifest.write_text(manifest.read_text().split("[[bin]]")[0]
                            + '[lib]\nproc-macro=true\npath="main.rs"\ntest=false\n')
        check(root, """#![warn(clippy::missing_inline_in_public_items)]
extern crate proc_macro;
#[proc_macro]
pub fn echo(input: proc_macro::TokenStream) -> proc_macro::TokenStream { input }
""", {LINT}, Counter(), clippy=True)
