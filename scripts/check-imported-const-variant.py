"""Compare imported private enum payloads with pinned Clippy."""
from collections import Counter
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from nagz_differential import require
from rule_controls import BINARY, check, driver, locations, package

LINT = "clippy::borrow_interior_mutable_const"
PROVIDER = """#![allow(dead_code, clippy::declare_interior_mutable_const)]
use std::sync::atomic::AtomicU32;
enum Slot {
    Counter(AtomicU32),
    Number(u32),
    Vacant,
}
pub struct Entry(Slot);
pub const ACTIVE: Entry = Entry(Slot::Counter(AtomicU32::new(12)));
pub const PLAIN: Entry = Entry(Slot::Number(12));
pub const EMPTY: Entry = Entry(Slot::Vacant);
"""
CONSUMER = """#![warn(clippy::borrow_interior_mutable_const)]
fn main() {
    let _ = &depot::ACTIVE; // borrow
    let _ = &depot::PLAIN;
    let _ = &depot::EMPTY;
}
"""


def expected(reference, initializer, with_borrow):
    source = reference / "provider.rs"
    source.write_text(initializer)
    library = reference / "libdepot.rlib"
    subprocess.run(["rustc", "--edition=2024", "--crate-name=depot",
                    "--crate-type=rlib", "-o", library, source],
                   check=True, timeout=180)
    findings = driver(reference, CONSUMER, {LINT}, externs=(f"depot={library}",))
    marked = Counter((line, text.index("&") + 1)
                     for line, text in enumerate(CONSUMER.splitlines(), 1)
                     if with_borrow and text.endswith("// borrow"))
    actual = Counter()
    for site, count in locations(findings).items():
        actual[site.line, site.column] += count
    require("pinned imported active-value sites", marked, actual)
    return findings


def main():
    edited = PROVIDER.replace("Slot::Counter(AtomicU32::new(12))", "Slot::Vacant")
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        reference = Path(folder).resolve()
        original_reference = expected(reference, PROVIDER, True)
        edited_reference = expected(reference, edited, False)
        root = package(reference)
        with (root / "Cargo.toml").open("a") as manifest:
            manifest.write('\n[dependencies]\ndepot={path="depot"}\n')
        dependency = root / "depot"
        dependency.mkdir()
        (dependency / "Cargo.toml").write_text(
            '[package]\nname="depot"\nversion="0.1.0"\nedition="2024"\n'
            '[lib]\npath="lib.rs"\ntest=false\n'
        )
        source = dependency / "lib.rs"
        source.write_text(PROVIDER)
        subprocess.run(["cargo", "generate-lockfile", "--offline", "--quiet"],
                       cwd=root, check=True, timeout=180)
        original_report = check(root, CONSUMER, {LINT}, original_reference, clippy=True)
        source.write_text(edited)
        edited_report = check(root, CONSUMER, {LINT}, edited_reference, clippy=True)
        compare_served(BINARY, root, reference / "cache", source,
                       [(PROVIDER, original_report), (edited, edited_report),
                        (PROVIDER, original_report)], clippy=True)
        if (root / "target").exists() or (dependency / "target").exists():
            raise ValueError("inspected workspace produced build output")
    print("Pinned private imported variants and served dependency reversal matched.")


if __name__ == "__main__":
    main()
