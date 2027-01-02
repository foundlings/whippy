"""Compare forwarded vec inputs and served reversals with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::useless_vec"
SOURCE = """macro_rules! walk { ($x:expr, $a:expr, $b:expr) => {{ for _ in $a {} for _ in $b {} }}; }
macro_rules! read { ($v:expr) => {{ combine($v.iter().sum(), $v.iter().sum()) }}; }
macro_rules! keep { ($v:expr) => {{ take($v); for _ in $v {} }}; }
fn combine(_: usize, _: usize) {}
fn take(_: Vec<usize>) {}
fn main() {
    walk!(0, vec![1, 2], vec![3; 2]);
    read!(vec![4]);
    keep!(vec![5]);
}
#[allow(clippy::useless_vec)]
fn quiet() { read!(vec![4]); }
macro_rules! ignore { ($e:expr) => { () }; }
fn discarded() { ignore!(vec![1]); }
mod custom {
    use super::combine;
    macro_rules! vec { (4) => { [4usize] }; }
    fn f() { read!(vec![4]); }
}
macro_rules! consume { ($x:expr) => { take($x) }; }
macro_rules! nested { ($x:expr) => {{ consume!($x); for _ in $x {} }}; }
fn indirect() { nested!(vec![7]); }
"""


if __name__ == "__main__":
    changed = SOURCE.replace('read!(vec![4])', 'keep!(vec![4])', 1)
    reversal(LINT, SOURCE, (7, 7, 8), changed, (7, 7), applicability="MachineApplicable")
