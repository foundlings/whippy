"""Compare written dbg arguments to standard printing macros with Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::dbg_macro)]
fn log(s: &str) {
    println!("value: {:?}", dbg!(s));
    print!("{}", dbg!(s));
    eprintln!("{}", std::dbg!(s));
    eprint!("{}", dbg!(s));
}
fn shadow(s: &str) {
    macro_rules! dbg { ($x:expr) => { $x } }
    println!("{}", dbg!(s));
}
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::dbg_macro", SOURCE, (3, 4, 5, 6), SOURCE.replace("deny(", "allow("),
             applicability="MachineApplicable")
