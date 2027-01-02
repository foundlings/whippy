"""Resolve the size_of type argument and preserve its written name in BITS edits."""
import json
import os
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import BINARY, edits, package

LINT = "clippy::manual_bits"
SOURCE = """#![warn(clippy::manual_bits)]
use std::mem::size_of;
type Count = u64;
type Flag = bool;
fn widths() {
    type Signed = i16;
    let _ = size_of::<Count>() * 8;
    8 * size_of::<Signed>();
    let _ = 8 * size_of::<usize>();
    let _ = size_of::<Flag>() * 8;
    let _ = size_of::<Count>() * 4;
    #[allow(clippy::manual_bits)]
    let _ = size_of::<Count>() * 8;
}
#[deny(clippy::manual_bits)]
fn local() {
    type Word = u32;
    size_of::<Word>() * 8;
}
fn shadowed() {
    type u32 = bool;
    let _ = size_of::<u32>() * 8;
}
fn lookalike() {
    fn size_of<T>() -> usize { 3 }
    let _ = size_of::<Count>() * 8;
}
fn main() {}
"""
EDITED = SOURCE.replace("type Count = u64", "type Count = bool")


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        for profile in (False, True):
            before = compare(folder, root, LINT, SOURCE, (7, 8, 9, 18), companions=0,
                             applicability="MachineApplicable", clippy=profile)
            after = compare(folder, root, LINT, EDITED, (8, 9, 18), companions=0,
                            applicability="MachineApplicable", clippy=profile)
            edits(root, (SOURCE, before), (EDITED, after), clippy=profile)
        isolated = shutil.copy2(BINARY, folder / "whippy")
        result = subprocess.run([isolated, root, "--message-format=json"], capture_output=True,
                                timeout=180, env=dict(os.environ, WHIPPY_CACHE_DIR=""))
        report = json.loads(result.stdout)
        assert any(gap["kind"] == "worker_missing" for gap in report["configuration_gaps"])
        assert not any(row["code"] == LINT for row in report["diagnostics"])
