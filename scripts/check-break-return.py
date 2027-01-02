"""Compare returned break targets and edits with the pinned driver."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::return_and_then"
SOURCE = """#![warn(clippy::return_and_then)]
#![allow(clippy::never_loop)]
fn nearest(x: Option<u8>) -> Option<u8> {
    loop {
        break x.and_then(|n| if n > 0 { Some(n + 1) } else { None });
    }
}
#[deny(clippy::return_and_then)]
fn routed(x: Option<u8>) -> Option<u8> {
    'outer: loop {
        let _discarded = 'inner: loop {
            break 'outer x.and_then(|n| if n > 0 { Some(n + 2) } else { None });
        };
        break 'outer None;
    }
}
fn block(x: Result<u8, ()>) -> Result<u8, ()> {
    return 'value: {
        break 'value x.and_then(|n| if n > 0 { Ok(n + 3) } else { Err(()) });
    };
}
fn arm(x: Option<u8>, take: bool) -> Option<u8> {
    match take {
        true => loop {
            break x.and_then(|n| if n > 0 { Some(n + 4) } else { None });
        },
        false => None,
    }
}
fn mapped(x: Option<u8>) -> Option<u8> { loop { break x.and_then(|n| Some(n + 1)); } }
fn discarded(x: Option<u8>) -> Option<u8> {
    let _local = loop { break x.and_then(|n| if n > 0 { Some(n) } else { None }); };
    let _other = x.and_then(|n| if n > 0 { Some(n) } else { None });
    None
}
struct Fake;
impl Fake { fn and_then(self, f: impl FnOnce(u8) -> Option<u8>) -> Option<u8> { f(1) } }
fn custom(x: Fake) -> Option<u8> { loop { break x.and_then(|n| if n > 0 { Some(n) } else { None }); } }
#[allow(clippy::return_and_then)]
fn quiet(x: Option<u8>) -> Option<u8> { loop { break x.and_then(|n| if n > 0 { Some(n) } else { None }); } }
fn borrowed() -> Option<usize> {
    loop { break String::from("prefix").strip_prefix('p').and_then(|n| if n.is_empty() { None } else { Some(n.len()) }); }
}
fn main() {}
"""
EDITED = SOURCE.replace("break 'outer x", "break 'inner x")


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (5, 12, 19, 25), companions=0,
                             applicability="MachineApplicable", clippy=profile)
            after = compare(folder, root, LINT, EDITED, (5, 19, 25), companions=0,
                            applicability="MachineApplicable", clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
