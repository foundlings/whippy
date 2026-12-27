"""Compare the lints decided by name resolution against Clippy on a local control."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

LINTS = ["disallowed_methods", "disallowed_types", "let_underscore_must_use", "clone_on_copy"]
NAMES = {f"clippy::{name}" for name in LINTS}
os.environ["CARGO_NET_OFFLINE"] = "true"
root = Path(tempfile.mkdtemp(prefix="resolved.", dir="scratch"))
print(root, flush=True)
(root / "Cargo.toml").write_text(
    '[workspace]\n[package]\nname = "control"\nversion = "0.1.0"\nedition = "2024"\n'
    "[lints.clippy]\n" + "".join(f'{name} = "warn"\n' for name in LINTS))
(root / "clippy.toml").write_text(
    'disallowed-methods = ["std::env::var", "std::thread::sleep", "std::process::exit",\n'
    '    "std::result::Result::unwrap_or",\n'
    # A grouped re-export of a local item is out of Clippy's reach, a single one is not.
    '    "control::Grouped::mint", "control::Single::mint"]\n'
    'disallowed-types = ["std::sync::Mutex", "std::sync::RwLock",\n'
    '    "std::collections::HashMap"]\n')
(root / "src").mkdir()
shutil.copyfile("corpus/resolved/lib.rs", root / "src/lib.rs")
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)

reference = subprocess.run(["cargo", "clippy", "--offline", "--message-format=json"],
                           cwd=root, stdout=subprocess.PIPE, check=True)
expected = Counter()
for line in reference.stdout.splitlines():
    record = json.loads(line)
    if record["reason"] != "compiler-message" or not record["message"].get("code"):
        continue
    message = record["message"]
    if message["code"]["code"] in NAMES:
        span = next(item for item in message["spans"] if item["is_primary"])
        expected[(message["code"]["code"], span["line_start"], span["column_start"])] += 1
if {code for code, _, _ in expected} != NAMES:
    raise ValueError(f"a lint has no Clippy control: {sorted(expected)}")

scan = subprocess.run([os.environ.get("WHIPPY", "target/release/whippy"), root,
                       "--message-format=json"], stdout=subprocess.PIPE, check=False)
report = json.loads(scan.stdout)
(root / "report.json").write_bytes(scan.stdout)
actual = Counter((d["code"], d["line"], d["column"]) for d in report["diagnostics"]
                 if d["code"] in NAMES)
print("found", (expected & actual).total(), "missed", (expected - actual).total(),
      "false", (actual - expected).total())
if expected != actual:
    raise ValueError({"missed": sorted(expected - actual), "false": sorted(actual - expected)})
