"""Compare standard library stability diagnostics with pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::incompatible_msrv)]
#[clippy::msrv = "1.3.0"]
mod sample {
use std::time::Duration;
use std::thread::sleep as pause;
fn wait() { pause(Duration::new(1, 0)); }
#[clippy::msrv = "1.2.0"]
fn hold(_: Option<Duration>) {}
fn run() {
    let _ = core::iter::once_with(|| 2);
    let _ = std::iter::repeat_n(7, 4);
    let _ = std::io::ErrorKind::InvalidFilename;
}
#[clippy::msrv = "1.87.0"]
fn supported() { let _ = std::io::ErrorKind::InvalidFilename; }
fn repeat_n(_: u8, _: u8) {}
fn local_call() { repeat_n(1, 2); }
}
fn main() {}
"""

if __name__ == "__main__":
    reversal("clippy::incompatible_msrv", SOURCE, (6, 8, 10, 11, 12), SOURCE.replace("deny(", "allow("))
