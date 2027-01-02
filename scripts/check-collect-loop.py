"""Distinguish loop conditions and same-iteration uses from repeated consumers."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::needless_collect"
SOURCE = """#![warn(clippy::needless_collect)] #![allow(clippy::never_loop)]
fn headers(v: Vec<usize>) {
    let bound = v.iter().collect::<Vec<_>>();
    for _ in 0..bound.len() { break; }
}
fn comparison(v: Vec<usize>) {
    let mut check = v.iter().collect::<Vec<_>>();
    while 1 == check.len() { break; }
}
fn condition(v: Vec<usize>) {
    let mut test = v.iter().collect::<Vec<_>>();
    while let Some(i) = Some(test.len()) { drop(i); break; }
}
fn controls(v: Vec<usize>) {
    let spare = v.iter().collect::<Vec<_>>();
    for _ in 0..spare.len() { break; }
    drop(0);
    let live = v.iter().collect::<Vec<_>>();
    for _ in 0..live.len() { break; }
    drop(live);
    let captured = v.iter().collect::<Vec<_>>();
    for _ in 0..captured.len() { break; }
    println!("{captured:?}");
    let outer = v.iter().collect::<Vec<_>>();
    for _ in 0..4 { outer.len(); }
    #[allow(clippy::needless_collect)]
    let quiet = v.iter().collect::<Vec<_>>();
    for _ in 0..quiet.len() { break; }
}
struct Fake;
impl Fake { fn collect<T>(&self) -> Vec<usize> { Vec::new() } }
fn custom(fake: Fake) {
    let fake_len = fake.collect::<Vec<usize>>();
    for _ in 0..fake_len.len() { break; }
}
#[deny(clippy::needless_collect)]
fn membership(v: &[usize], mut n: usize) {
    for i in 0..3 {
        let y: Vec<usize> = v.iter().map(|k| k * k).collect();
        let z: Vec<usize> = v.iter().map(|k| k * k).collect();
        y.contains(&i);
        for j in 0..3 { z.contains(&j); }
    }
    while n > 0 {
        let y: Vec<usize> = v.iter().map(|k| k * k).collect();
        let z: Vec<usize> = v.iter().map(|k| k * k).collect();
        y.contains(&n);
        n -= 1;
        drop(z);
    }
    loop {
        let y: Vec<usize> = v.iter().map(|k| k * k).collect();
        let z: Vec<usize> = v.iter().map(|k| k * k).collect();
        y.contains(&n);
        drop(z);
        break;
    }
    while let Some(i) = Some(n) {
        let y: Vec<usize> = v.iter().map(|k| k * k).collect();
        let z: Vec<usize> = v.iter().map(|k| k * k).collect();
        if n < 4 { y.contains(&n); } else { break; }
        drop(z);
        break;
    }
    let mut seen = 0;
    let effect: Vec<usize> = v.iter().map(|k| { seen += 1; *k }).collect();
    for _ in 0..effect.len() { drop(seen); }
}
fn capture(v: Vec<usize>) {
    let values = v.iter().collect::<Vec<_>>();
    for _ in 0..values.len() { println!("{values:?}"); }
}
fn main() {}
"""
EDITED = SOURCE.replace("0..bound.len() { break; }", "0..bound.len() { drop(&bound); break; }")


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            lines = (3, 7, 11, 39, 45, 52, 59)
            before = compare(folder, root, LINT, SOURCE, lines, companions=0,
                             applicability=("MaybeIncorrect",) * 2, clippy=profile)
            after = compare(folder, root, LINT, EDITED, lines[1:], companions=0,
                            applicability=("MaybeIncorrect",) * 2, clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
