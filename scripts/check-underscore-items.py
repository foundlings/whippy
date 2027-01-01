"""Compare used_underscore_items with the pinned driver before and after an edit."""
from ordered_controls import reversal

LINT = "clippy::used_underscore_items"
SOURCE = """#![warn(clippy::used_underscore_items)]
fn _work() {}
const _NUM: u8 = 0;
static _DATA: u8 = 0;
struct _Tag;
enum Kind { _Hidden }
struct Thing;
impl Thing { fn _run(self) {} }
fn main() {
    let _ = _work;
    _work();
    let _ = _NUM;
    let _ = _DATA;
    let _ = _Tag;
    let _ = _Tag {};
    let _ = Kind::_Hidden;
    let _ = Thing::_run;
    Thing._run();
    let _local = 1;
    let _ = _local;
    fn __skip() {}
    __skip();
    #[allow(clippy::used_underscore_items)]
    _work();
    unsafe extern "C" { fn _foreign(); }
    unsafe { _foreign(); }
    #[expect(clippy::used_underscore_items)]
    fn _quiet() {}
    _quiet();
    #[automatically_derived]
    impl Thing { fn generated() { _quiet(); _work(); } }
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("_work", "work").replace("_NUM", "NUM").replace("_DATA", "DATA").replace("_Tag", "Tag").replace("_Hidden", "Hidden").replace("_run", "run")
    reversal(LINT, SOURCE, (10, 11, 12, 13, 14, 15, 16, 17, 18), changed, applicability=None)
