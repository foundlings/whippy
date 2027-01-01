"""Compare indexed and borrowed field swaps against custom dereference."""
from ordered_controls import reversal

LINT = "clippy::manual_swap"
SOURCE = """struct Pair { x: u32, y: u32 }
struct Holder<'a>(&'a mut Pair);
fn main() {
    let mut v = vec![1, 2];
    let t = v[0];
    v[0] = v[1];
    v[1] = t;
    let mut p = Pair { x: 1, y: 2 };
    let s = Holder(&mut p);
    let t = s.0.x;
    s.0.x = s.0.y;
    s.0.y = t;
}
struct Wrapper(Pair);
impl std::ops::Deref for Wrapper {
    type Target = Pair;
    fn deref(&self) -> &Pair { &self.0 }
}
impl std::ops::DerefMut for Wrapper {
    fn deref_mut(&mut self) -> &mut Pair { &mut self.0 }
}
fn controls(mut w: Wrapper) {
    let t = w.x;
    w.x = w.y;
    w.y = t;
    let mut v = vec![1, 2, 3];
    let a = v[0];
    v[0] = v[1];
    v[2] = a;
}
#[allow(clippy::manual_swap)]
fn quiet() {
    let mut v = vec![1, 2];
    let a = v[0];
    v[0] = v[1];
    v[1] = a;
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace('v[1] = t;', 'v[1] = 0;')
    reversal(LINT, SOURCE, (5, 10), changed, (10,), applicability="MachineApplicable")
