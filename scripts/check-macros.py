"""Compare macro-related lints against Clippy on local and external macro_rules."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

LINTS = ["unwrap_used", "expect_used", "panic", "print_stdout", "print_stderr",
         "disallowed_macros"]
NAMES = {f"clippy::{name}" for name in LINTS}
os.environ["CARGO_NET_OFFLINE"] = "true"
root = Path(tempfile.mkdtemp(prefix="macros.", dir="scratch"))
print(root, flush=True)
(root / "Cargo.toml").write_text(
    '[workspace]\nresolver = "3"\nmembers = ["app", "helper"]\n'
    "[workspace.lints.clippy]\n" + "".join(f'{name} = "warn"\n' for name in LINTS))
(root / "clippy.toml").write_text(
    'disallowed-macros = [{ path = "std::println" }, { path = "std::dbg" },'
    ' { path = "std::eprintln" }, { path = "std::panic" }]\n')
for name, source, extra in [
    ("app", "main.rs", '[dependencies]\nhelper = { path = "../helper" }\n'),
    ("helper", "helper.rs", ""),
]:
    (root / name / "src").mkdir(parents=True)
    (root / name / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\n'
        f"[lints]\nworkspace = true\n{extra}")
    target = "main.rs" if name == "app" else "lib.rs"
    shutil.copyfile(Path("corpus/macros") / source, root / name / "src" / target)
# Clippy lets a build script print: that is how it talks to Cargo.
(root / "app" / "build.rs").write_text(
    'fn main() {\n    println!("cargo:rerun-if-changed=build.rs");\n    eprint!("note");\n}\n')
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)

reference = subprocess.run(["cargo", "clippy", "--offline", "--message-format=json"],
                           cwd=root, stdout=subprocess.PIPE, check=True)
# Sites in the standard library's own definitions are outside the workspace.
expected = Counter()
for line in reference.stdout.splitlines():
    record = json.loads(line)
    if record["reason"] != "compiler-message" or not record["message"].get("code"):
        continue
    message = record["message"]
    code = message["code"]["code"]
    span = next(item for item in message["spans"] if item["is_primary"])
    path = span["file_name"]
    if code not in NAMES or record["target"]["kind"] == ["custom-build"] or path.startswith("/"):
        continue
    expected[(code, path, span["line_start"], span["column_start"])] += 1
deep = ("clippy::disallowed_macros", "helper/src/lib.rs")
if not any(site[:2] == deep for site in expected):
    raise ValueError(f"missing Clippy control: {sorted(expected)}")

scan = subprocess.run([os.environ.get("WHIPPY", "target/release/whippy"), root,
                       "--message-format=json"], stdout=subprocess.PIPE, check=False)
report = json.loads(scan.stdout)
(root / "report.json").write_bytes(scan.stdout)
# Clippy checks each library once per compilation; count a site once per mode.
actual = Counter()
seen = set()
for d in report["diagnostics"]:
    if d["code"] not in NAMES or d["path"].startswith("/") or d["path"] == "app/build.rs":
        continue
    site = (d["code"], d["path"], d["line"], d["column"])
    if d["mode"] == "normal":
        actual[site] += 1
build_script = sorted(d["code"] for d in report["diagnostics"]
                      if d["code"].startswith("clippy::print_") and d["path"] == "app/build.rs")
print("found", (expected & actual).total(), "missed", (expected - actual).total(),
      "false", (actual - expected).total())
print("expansion", report.get("expansion"))
print("gaps", [gap for gap in report["configuration_gaps"] if gap["kind"] == "unexpanded"])
printed = sorted(m["message"]["code"]["code"]
                 for m in (json.loads(line) for line in reference.stdout.splitlines())
                 if m["reason"] == "compiler-message" and m["target"]["kind"] == ["custom-build"]
                 and (m["message"].get("code") or {}).get("code", "").startswith("clippy::print_"))
if printed != ["clippy::print_stderr"] or build_script != printed:
    raise ValueError({"clippy in build script": printed, "whippy": build_script})
if expected != actual:
    raise ValueError({"missed": sorted(expected - actual), "false": sorted(actual - expected)})
if report["expansion"]["cannot_reach_a_rule"] < 1:
    raise ValueError("the chain without a target was expanded")
