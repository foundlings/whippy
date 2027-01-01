"""Compare suspicious_map with the pinned driver before and after an edit."""
from ordered_controls import reversal

LINT = "clippy::suspicious_map"
SOURCE = r"""fn main() {
    let add = |n| n + 3;
    let _ = (0..8).map(add).count();
    let twice = |n| n * 2;
    let _ = (1..9).map(twice).count();
    let mut sum = 0;
    let add = |n| { sum += n; n };
    let _ = (0..8).map(add).count();
    let update = |n| sum += n;
    let _ = (0..8).map(update).count();
    let _ = Custom.map(twice).count();
    #[allow(clippy::suspicious_map)]
    let _ = (0..8).map(twice).count();
}
struct Custom;
impl Custom {
    fn map(self, _: impl Fn(i32) -> i32) -> Self { self }
    fn count(self) -> usize { 1 }
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace(".count()", ".collect::<Vec<_>>()", 2)
    reversal(LINT, SOURCE, (3, 5), changed)
