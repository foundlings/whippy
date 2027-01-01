"""Compare empty iterators in written expressions and macro arguments."""
from ordered_controls import reversal

LINT = "clippy::iter_on_empty_collections"
SOURCE = """#![warn(clippy::iter_on_empty_collections)]
#![allow(clippy::iter_next_slice)]
struct Custom;
impl Custom { fn iter(&self) {} }
macro_rules! generated { () => { [].iter().next() } }
fn main() {
    let _: Option<u8> = [].into_iter().next();
    let _: Option<&u8> = [].iter().next();
    let _: Option<&mut u8> = [].iter_mut().next();
    assert_eq!(None.iter().next(), Option::<&i32>::None);
    assert_eq!(None.iter_mut().next(), Option::<&mut i32>::None);
    assert_eq!(None.into_iter().next(), Option::<i32>::None);
    let _ = [1].iter();
    let _ = if true { [].iter() } else { [1].iter() };
    let v = Some(vec![2]);
    let _ = v.as_ref().map_or([].iter(), |x| x.iter());
    let _: Option<&u8> = generated!();
    { use Custom as None; None.iter(); }
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("[].into_iter()", "std::iter::empty()", 1)
    reversal(LINT, SOURCE, (7, 8, 9, 10, 11, 12), changed, (8, 9, 10, 11, 12), applicability="MaybeIncorrect")
