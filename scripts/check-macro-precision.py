"""Compare default warnings and served reversals against pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::excessive_precision"
SOURCE = """#![allow(dead_code)]
fn main() {
    let _: Vec<f32> = vec![0.123_456_789];
    let _: Vec<f64> = vec![0.123_456_789_123_456_789];
    println!("{:?}", 8.888_888_888_888_888_888_888);
    let _: Vec<f64> = vec![0.123_456_789];
    println!("{:?}", 1.25);
}
#[allow(clippy::excessive_precision)]
fn quiet() { let _: Vec<f32> = vec![0.123_456_789]; }
mod local {
    macro_rules! println { ($fmt:expr, $arg:expr) => { () }; }
    macro_rules! vec { ($arg:expr) => { Vec::new() }; }
    fn custom() {
        let _: Vec<f32> = vec![0.123_456_789];
        println!("{:?}", 8.888_888_888_888_888_888_888);
    }
}
"""


if __name__ == "__main__":
    changed = SOURCE.replace('Vec<f32>', 'Vec<f64>', 1)
    reversal(LINT, SOURCE, (3, 4, 5), changed, (4, 5), applicability='MachineApplicable')
