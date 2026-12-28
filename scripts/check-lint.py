"""Compare one lint against Clippy on its control in corpus/typed: LINT [LINT...]."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

os.environ["CARGO_NET_OFFLINE"] = "true"
failed = []
for name in sys.argv[1:]:
    code = name if name in {"dropping_copy_types"} else f"clippy::{name}"
    root = Path(tempfile.mkdtemp(prefix=f"{name}.", dir="scratch"))
    group = "rust" if code == name else "clippy"
    (root / "Cargo.toml").write_text(
        '[workspace]\n[package]\nname = "control"\nversion = "0.1.0"\nedition = "2024"\n'
        f'[lints.{group}]\n{name} = "warn"\n')
    if name == "wildcard_enum_match_arm":
        (root / "shapes/src").mkdir(parents=True)
        (root / "shapes/Cargo.toml").write_text('[package]\nname="shapes"\nversion="0.1.0"\nedition="2024"\n')
        (root / "shapes/src/lib.rs").write_text(
            "#[non_exhaustive] pub enum Open { First, Last, #[doc(hidden)] Internal }\n")
        with (root / "Cargo.toml").open("a") as manifest:
            manifest.write('[dependencies]\nshapes={path="shapes"}\n')
    (root / "src").mkdir()
    shutil.copyfile(f"corpus/typed/{name}.rs", root / "src/lib.rs")
    subprocess.run(["cargo", "generate-lockfile", "--offline", "-q"], cwd=root, check=True)
    reference = subprocess.run(["cargo", "clippy", "--offline", "-q", "--all-targets",
                                "--message-format=json"],
                               cwd=root, stdout=subprocess.PIPE, check=False)
    if reference.returncode:
        for line in reference.stdout.splitlines():
            message = json.loads(line).get("message") or {}
            if message.get("level") == "error":
                print(message.get("rendered"))
        raise ValueError(f"the control does not compile in {root}")
    expected = set()
    for line in reference.stdout.splitlines():
        record = json.loads(line)
        if record["reason"] != "compiler-message" or not record["message"].get("code"):
            continue
        message = record["message"]
        if message["code"]["code"] == code:
            # A lint with several primary spans is shown at the first of them.
            expected.add(min((item["line_start"], item["column_start"])
                             for item in message["spans"] if item["is_primary"]))
    if name == "wildcard_enum_match_arm" and {line for line, _ in expected} != {8, 9, 14}:
        raise ValueError(("unexpected visible variants", expected))
    if not expected:
        raise ValueError(f"{name} has no Clippy control in {root}")
    scan = subprocess.run([os.environ.get("WHIPPY", "target/release/whippy"), root,
                           "--message-format=json"], stdout=subprocess.PIPE, check=False)
    (root / "report.json").write_bytes(scan.stdout)
    actual = {(d["line"], d["column"]) for d in json.loads(scan.stdout)["diagnostics"]
              if d["code"] == code}
    print(name, "found", len(expected & actual), "missed", len(expected - actual),
          "false", len(actual - expected), root, flush=True)
    if expected != actual:
        print("  missed", sorted(expected - actual), "false", sorted(actual - expected))
        failed.append(name)
if failed:
    raise SystemExit(1)
