"""Compare private, grouped, visible and trait imports against the installed driver."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from live import reference
from oracle import Site, observations

source = Path("corpus/inference/imports.rs")
expected = reference(source)
if expected != [Site("unused_imports", source.name, line, column)
                for line, column in [(1, 17), (2, 5), (8, 17), (9, 5)]]:
    raise ValueError(expected)
with tempfile.TemporaryDirectory(dir="scratch") as directory:
    root = Path(directory)
    shutil.copyfile(source, root / source.name)
    (root / "Cargo.toml").write_text("""[workspace]
[package]
name="imports"
version="0.1.0"
edition="2024"
[[bin]]
name="imports"
path="imports.rs"
test=false
""")
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)
    result = subprocess.run([os.environ.get("WHIPPY","target/release/whippy"), root, "--message-format=json"],
                            stdout=subprocess.PIPE, check=False)
    actual = observations(json.loads(result.stdout))
    if result.returncode != 1 or actual != expected[:3]:
        raise ValueError((expected, actual))
    print("Direct and grouped imports match, anonymous import unverified", actual)
