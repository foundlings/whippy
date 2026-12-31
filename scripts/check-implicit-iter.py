"""Compare standard implicit borrowed iteration with pinned Clippy and served scans."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from edit_observations import compare_served
from nagz_differential import require
from rule_controls import BINARY, check, driver, locations, package

NAME = "clippy::into_iter_on_ref"
NAMES = {NAME}
SOURCE = '''#![allow(unused, clippy::all)]
#![warn(clippy::into_iter_on_ref)]
use std::{path::{Path, PathBuf}, rc::Rc, sync::Arc};
struct Foreign; struct Marker;
impl Foreign { fn into_iter(self) {} }
fn main() {
    let _ = Rc::from(&[Marker][..]).into_iter();
    let _ = Arc::from(&[Marker][..]).into_iter();
    let _ = Path::new("alpha/beta").into_iter();
    let _ = PathBuf::from("alpha/beta").into_iter();
    let _ = vec![1_u8, 2].into_iter();
    let _ = IntoIterator::into_iter(Path::new("alpha"));
    let _ = Foreign.into_iter();
    let values = vec![1_u8, 2];
    let _ = (&values).into_iter();
}
'''


def main():
    with TemporaryDirectory(prefix="whippy-implicit-iter-", dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (None, "clippy"):
            for level in ("warn", "deny", "allow"):
                source = SOURCE.replace("#![warn(clippy::into_iter_on_ref)]",
                                        f"#![{level}(clippy::into_iter_on_ref)]", 1)
                reference = driver(folder, source, NAMES)
                expected = locations(reference)
                if level == "allow":
                    require((profile, level, "pinned silence"), Counter(), expected)
                else:
                    severity = "warning" if level == "warn" else "error"
                    observed = Counter((site.line, site.level) for site in expected.elements())
                    wanted = Counter({(line, severity): 1 for line in (7, 8, 9, 10, 15)})
                    require((profile, level, "pinned starts"), wanted, observed)
                report = check(root, source, NAMES, reference, clippy=profile == "clippy")
                if level == "warn":
                    clean_source = source
            original = clean_source
            edited = original.replace('Path::new("alpha/beta").into_iter()',
                                      'Path::new("alpha/beta").iter()', 1)
            original_reference = driver(folder, original, NAMES)
            edited_reference = driver(folder, edited, NAMES)
            original_report = check(root, original, NAMES, original_reference,
                                    clippy=profile == "clippy")
            edited_report = check(root, edited, NAMES, edited_reference,
                                  clippy=profile == "clippy")
            compare_served(BINARY, root, folder / f"cache-{profile or 'default'}",
                           root / "main.rs",
                           [(original, original_report), (edited, edited_report),
                            (original, original_report)], profile=profile)
    print("Implicit borrowed iteration levels and served reversal matched.")


if __name__ == "__main__":
    main()
