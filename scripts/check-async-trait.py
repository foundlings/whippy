"""Which lints Clippy reports inside an async_trait method, against Whippy."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

LINTS = ["as_conversions", "arithmetic_side_effects", "unwrap_used", "expect_used", "panic",
         "print_stdout", "let_underscore_must_use", "clone_on_copy", "collapsible_if",
         "match_same_arms"]
os.environ["CARGO_NET_OFFLINE"] = "true"
root = Path(tempfile.mkdtemp(prefix="async-trait.", dir="scratch"))
(root / "Cargo.toml").write_text(
    '[workspace]\n[package]\nname = "control"\nversion = "0.1.0"\nedition = "2024"\n'
    '[dependencies]\nasync-trait = "0.1"\n[lints.clippy]\n'
    + "".join(f'{name} = "warn"\n' for name in LINTS))
(root / "src").mkdir()
shutil.copyfile("corpus/typed/async_trait.rs", root / "src/lib.rs")
subprocess.run(["cargo", "generate-lockfile", "--offline", "-q"], cwd=root, check=True)
reference = subprocess.run(["cargo", "clippy", "--offline", "-q", "--message-format=json"],
                           cwd=root, stdout=subprocess.PIPE, check=True)
names = {f"clippy::{name}" for name in LINTS} | {"dropping_copy_types"}
expected = Counter()
for line in reference.stdout.splitlines():
    record = json.loads(line)
    message = record.get("message") or {}
    code = (message.get("code") or {}).get("code")
    if record["reason"] == "compiler-message" and code in names:
        expected[(code, *min((s["line_start"], s["column_start"])
                             for s in message["spans"] if s["is_primary"]))] += 1
source = (root / "src/lib.rs").read_text().splitlines()
split = next(n for n, text in enumerate(source, 1) if "async fn plain" in text)
method = {code for code, line, _ in expected if line < split}
plain = {code for code, line, _ in expected if line >= split}
if not plain or ("clippy::unwrap_used", 30, 17) not in expected:
    raise ValueError(f"missing Clippy control: {sorted(expected)}")
print("silenced inside async_trait:", sorted(plain - method))
scan = subprocess.run([os.environ.get("WHIPPY", "target/release/whippy"), root,
                       "--message-format=json"], stdout=subprocess.PIPE, check=False)
(root / "report.json").write_bytes(scan.stdout)
actual = Counter((d["code"], d["line"], d["column"])
                 for d in json.loads(scan.stdout)["diagnostics"] if d["code"] in names)
print("found", (expected & actual).total(), "missed", (expected - actual).total(),
      "false", (actual - expected).total())
if expected != actual:
    raise ValueError({"missed": sorted(expected - actual), "false": sorted(actual - expected)})
