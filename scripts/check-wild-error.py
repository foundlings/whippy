"""Check written cases, default silence and served reversals against pinned Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import reversal
from rule_controls import check, driver, package, require

LINT = "clippy::match_wild_err_arm"
SOURCE = """#![warn(clippy::match_wild_err_arm)]
fn read(val: Result<u32, u8>) {
    match val { Ok(_) => (), Err(_) => panic!("oops") }
    match val { Ok(_) => (), Err(_why) => { panic!(); } }
    match val { Ok(_) => (), Err(_why) => panic!("{}", _why) }
    match val { Ok(_) => (), Result::Err(_) => panic!() }
    match val { Ok(_) => (), Err(_) => () }
    #[allow(clippy::match_wild_err_arm)]
    match val { Ok(_) => (), Err(_) => panic!() }
}
const fn constant(val: Result<u32, u8>) {
    match val { Ok(_) => (), Err(_) => panic!() }
}
mod own {
    enum Result { Ok, Err(u8) }
    use Result::*;
    fn read(val: Result) { match val { Ok => (), Err(_) => panic!() } }
}
fn custom(val: Result<u32, u8>) {
    macro_rules! panic { () => { () }; }
    match val { Ok(_) => (), Err(_) => panic!() }
}
fn main() {}
"""



def main():
    changed = SOURCE.replace('panic!("oops")', '()')
    reversal(LINT, SOURCE, (3, 4), changed, (4,))
    default = SOURCE.split("\n", 1)[1]
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        require("driver default silence", Counter(), driver(folder, default, {LINT}))
        check(root, default, {LINT}, Counter())


if __name__ == "__main__":
    main()
