"""Verify selected upstream UI files. Fetch only when explicitly requested."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

REVISION = "0ef1bc386059596dada8fb65b50425aab2ea637a"
ROOT = Path("corpus/clippy")


def blob(data):
    return hashlib.sha1(f"blob {len(data)}\0".encode() + data).hexdigest()


parser = argparse.ArgumentParser()
parser.add_argument("--fetch", action="store_true")
args = parser.parse_args()
files = json.loads((ROOT / "blobs.json").read_text())
if "ui/unwrap_expect_used.rs" not in files or "ui/unwrap_expect_used.stderr" not in files:
    raise ValueError("missing positive control")
for name, expected in files.items():
    path = ROOT / name
    if not path.exists() and args.fetch:
        url = f"https://raw.githubusercontent.com/rust-lang/rust/{REVISION}/src/tools/clippy/tests/{name}"
        data = subprocess.check_output(["curl", "-fsSL", "--max-time", "30", "--retry", "2", url])
        if blob(data) != expected:
            raise ValueError(f"unexpected upstream blob for {name}")
        path.parent.mkdir(exist_ok=True, parents=True)
        with path.open("xb") as output:
            output.write(data)
        print(name, flush=True)
    if blob(path.read_bytes()) != expected:
        raise ValueError(f"changed fixture {name}")
print("verified", len(files), "blobs")
