"""Check mutable receiver uses independently of other mutable arguments."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::needless_pass_by_ref_mut"
SOURCE = """#![warn(clippy::needless_pass_by_ref_mut)]
struct Meter { count: u32 }
impl Meter {
    fn idle(&mut self) {}
    #[deny(clippy::needless_pass_by_ref_mut)]
    async fn update(&mut self, left: &mut i32, right: &mut u32) {
        async { *left += 1; }.await;
    }
    async fn record(&mut self, left: &mut i32, right: &mut u32) {
        async { self.count += 1; *right += 1; }.await;
    }
    async fn all(&mut self, value: &mut u32, _spare: &mut i32) {
        async { self.count += 1; *value += 1; }.await;
    }
    fn read(&self) {}
    fn write(&mut self) { self.count += 1; }
    #[allow(clippy::needless_pass_by_ref_mut)]
    fn suppressed(&mut self) {}
    fn callback(&mut self) {}
}
trait Tick { fn tick(&mut self); }
impl Tick for Meter { fn tick(&mut self) {} }
fn main() { let _: fn(&mut Meter) = Meter::callback; }
"""
EDITED = SOURCE.replace("async { *left", "async { self.count += 1; *left")


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (4, 6, 6, 9), companions=0,
                             applicability="Unspecified", clippy=profile)
            after = compare(folder, root, LINT, EDITED, (4, 6, 9), companions=0,
                            applicability="Unspecified", clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
