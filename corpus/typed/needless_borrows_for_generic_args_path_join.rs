#![warn(clippy::needless_borrows_for_generic_args)]

use std::path::Path;

fn main() {
    let _ = Path::new("root").join(&"child"); // hit
    let _ = Path::new("root").join(&&"escaped\\child"); // hit
    let _ = Path::new("root").join("child"); // quiet
}

struct Custom;
impl Custom { fn join(&self, _: &&str) {} }
fn custom() { Custom.join(&"child"); }
