"""Compare explicit_iter_loop with pinned Clippy."""
from ordered_controls import reversal

LINT = "clippy::explicit_iter_loop"
SOURCE = """#![warn(clippy::explicit_iter_loop)]
struct Values(Vec<i32>);
impl<'a> IntoIterator for &'a Values {
    type Item=&'a i32;
    type IntoIter=std::slice::Iter<'a,i32>;
    fn into_iter(self)->Self::IntoIter { self.0.iter() }
}
impl<'a> IntoIterator for &'a mut Values {
    type Item=&'a mut i32;
    type IntoIter=std::slice::IterMut<'a,i32>;
    fn into_iter(self)->Self::IntoIter { self.0.iter_mut() }
}
impl Values {
    fn iter(&self)-><&Self as IntoIterator>::IntoIter { self.0.iter() }
    fn iter_mut(&mut self)->std::slice::IterMut<'_,i32> { self.0.iter_mut() }
}
fn main() {
    let mut v = Values(vec![]);
    for _ in v.iter() {}
    for _ in v.iter_mut() {}
    let r = &v;
    for _ in r.iter() {}
    for _ in v.iter().rev() {}
}
struct Other(Vec<i32>);
impl Other { fn iter(&self)->std::slice::Iter<'_,i32> { self.0.iter() } }
fn no_trait(x:Other) { for _ in x.iter() {} }
struct Different(Vec<i32>);
impl<'a> IntoIterator for &'a Different {
    type Item=&'a i32;
    type IntoIter=std::iter::Rev<std::slice::Iter<'a,i32>>;
    fn into_iter(self)->Self::IntoIter { self.0.iter().rev() }
}
impl Different { fn iter(&self)->std::slice::Iter<'_,i32> { self.0.iter() } }
fn mismatch(x:Different) { for _ in x.iter() {} }
"""


if __name__ == "__main__":
    quiet = SOURCE.replace(f"#![warn({LINT})]", "")
    reversal(LINT, SOURCE, (19, 20, 22), quiet, applicability="MachineApplicable")
    nested = SOURCE.replace("fn main() {", "").replace("struct Values", "fn main() { struct Values")
    quiet = nested.replace(f"#![warn({LINT})]", "")
    reversal(LINT, nested, (19, 20, 22), quiet, applicability="MachineApplicable")
