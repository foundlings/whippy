"""Separate necessary type evidence from actual Clippy decisions."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from live import reference

source = Path("corpus/inference/main.rs")
prefix = "clippy::"
names = ["arithmetic_side_effects", "default_numeric_fallback", "needless_pass_by_value"]
expected = {(s.lint.removeprefix(prefix), s.line, s.column) for s in reference(source)
            if s.lint.removeprefix(prefix) in names}
if expected != {(names[0], 7, 16), (names[1], 5, 21), (names[1], 8, 25), (names[2], 4, 19)}:
    raise ValueError(expected)

with tempfile.TemporaryDirectory(dir="scratch") as directory:
    root = Path(directory)
    shutil.copyfile(source, root / source.name)
    (root / "Cargo.toml").write_text("""[workspace]
[package]
name="control"
version="0.1.0"
edition="2024"
[[bin]]
name="control"
path="main.rs"
test=false
""")
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)
    result = subprocess.run(["target/release/whippy-worker", root, "--inference", "control"],
                            input='"main.rs"\n', text=True, stdout=subprocess.PIPE,
                            env=dict(os.environ, CARGO_NET_OFFLINE="true"), check=True)
    rows = json.loads(result.stdout)["evidence"]
    def coordinates(offset):
        prefix = source.read_bytes()[:offset].decode()
        return prefix.count("\n") + 1, len(prefix.split("\n")[-1]) + 1

    actual = {(name, *coordinates(offset)) for name, offset in rows}
    extras = {(names[0], 8, 17), (names[1], 6, 23), (names[2], 4, 37)}
    if actual != expected | extras:
        raise ValueError((expected - actual, actual - expected))
    print("Type candidates cover all controls but include these negative examples", sorted(extras))
