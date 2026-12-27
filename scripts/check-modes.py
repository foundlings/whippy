"""Compare all-target human Clippy multiplicity with the scanner on an isolated library."""
from pathlib import Path
from collections import Counter
import json
import re
import subprocess
import tempfile

folder = Path(tempfile.mkdtemp(prefix="modes.", dir="scratch"))
print(folder, flush=True)
(folder / "Cargo.toml").write_text("""
[workspace]
[package]
name="modes"
edition="2024"
version="0.1.0"
[lints.clippy]
as_conversions="deny"
""")
src = folder / "src"
src.mkdir()
(src / "lib.rs").write_text("""#[expect(clippy::too_many_arguments)]
pub fn shared() {}
#[cfg(test)]
#[expect(clippy::too_many_arguments)]
pub fn tests() {}
pub fn twice(x: u8) -> u32 { x as u16 as u32 }
""")
reference = subprocess.run(["cargo", "clippy", "--offline", "--workspace", "--all-targets",
                            "--color=never", "--", "-Dwarnings"], cwd=folder,
                           stderr=subprocess.PIPE, text=True, check=False)
(folder / "clippy.log").write_text(reference.stderr)
expected = Counter((int(line), int(column)) for line, column in
                   re.findall(r"--> src/lib.rs:(\d+):(\d+)", reference.stderr))
print("Clippy", expected)
if reference.returncode != 101 or expected[(4, 10)] != 1:
    raise ValueError(reference.stderr)
run = subprocess.run(["target/release/whippy", folder, "--message-format=json"],
                     stdout=subprocess.PIPE, check=False)
report = json.loads(run.stdout)
actual = Counter((d["line"], d["column"]) for d in report["diagnostics"])
print("whippy", actual)
if run.returncode != 1 or actual != expected:
    raise ValueError("all-target multiplicity mismatch")
