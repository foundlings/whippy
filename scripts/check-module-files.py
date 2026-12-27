"""Compare resolved module-file naming with Clippy across Cargo targets."""
from collections import Counter
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from oracle import Site

LINT = "clippy::mod_module_files"
ROOT = Path("scratch")
WHIPPY = Path("target/release/whippy").resolve()
os.environ["CARGO_NET_OFFLINE"] = "true"


def write(root, path, text):
    file = root / path
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(text)


def workspace(root):
    write(root, "Cargo.toml", """[package]
name = "module-files-control"
version = "0.1.0"
edition = "2024"

[workspace]

[lib]
name = "control_lib"
path = "src/lib.rs"

[[bin]]
name = "control_bin"
path = "src/main.rs"
""")
    write(root, "src/lib.rs", """#![warn(clippy::mod_module_files)]

mod external;
#[path = "override/mod.rs"] mod path_override;
#[path = "override/plain.rs"] mod plain;
mod inline { pub struct Thing; }
#[allow(clippy::mod_module_files)] mod allowed;

pub fn use_modules() {
    let _ = external::Thing;
    let _ = path_override::Thing;
    let _ = plain::Thing;
    let _ = inline::Thing;
    let _ = allowed::Thing;
}
""")
    write(root, "src/main.rs", """#![warn(clippy::mod_module_files)]

mod external;

fn main() {
    let _ = external::Thing;
}
""")
    write(root, "src/external/mod.rs", "pub struct Thing;\n")
    write(root, "src/override/mod.rs", "pub struct Thing;\n")
    write(root, "src/override/plain.rs", "pub struct Thing;\n")
    write(root, "src/allowed/mod.rs", "pub struct Thing;\n")
    write(root, "tests/module_target.rs", """#![warn(clippy::mod_module_files)]

mod target;

#[test]
fn target_module_is_reachable() {
    let _ = target::Thing;
}
""")
    write(root, "tests/target/mod.rs", "pub struct Thing;\n")


def unavailable_workspace(root):
    write(root, "Cargo.toml", """[package]
name = "module-files-unavailable"
version = "0.1.0"
edition = "2024"

[workspace]
""")
    write(root, "src/main.rs", """#![warn(clippy::mod_module_files)]

#[path = "build/generated.rs"] mod generated;

fn main() {}
""")


def lock(root):
    manifest = root / "Cargo.toml"
    text = manifest.read_text()
    if "[workspace]" not in text:
        manifest.write_text(text + "\n[workspace]\n")
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)


def clippy(root, target_args=(), *, allow_failure=False):
    run = subprocess.run(
        ["cargo", "clippy", "--offline", *target_args, "--message-format=json"],
        cwd=root,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    if not allow_failure and run.returncode:
        raise ValueError(run.stderr[-1000:])
    records = [json.loads(line) for line in run.stdout.splitlines() if line.startswith("{")]
    sites = Counter()
    errors = Counter()
    for record in records:
        if record.get("reason") != "compiler-message":
            continue
        message = record["message"]
        code = message.get("code")
        if not code:
            if message.get("level") == "error" and "couldn't find file" in message["message"]:
                errors["unavailable_module"] += 1
            continue
        name = code["code"].replace("-", "_")
        if name == LINT:
            primary = next(span for span in message["spans"] if span["is_primary"])
            path = Path(primary["file_name"])
            if path.is_absolute():
                path = path.relative_to(root)
            target = record.get("target", {}).get("name", "")
            sites[Site(LINT, path.as_posix(), primary["line_start"],
                       primary["column_start"]), target] += 1
        elif name.startswith("E"):
            errors[name] += 1
    return run.returncode, sites, errors


def whippy(root):
    run = subprocess.run(
        [str(WHIPPY), str(root), "--message-format=json"],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    report = json.loads(run.stdout)
    if run.returncode != {"clean": 0, "findings": 1, "incomplete": 3}[report["outcome"]]:
        raise ValueError((run.returncode, report["outcome"]))
    sites = Counter()
    for diagnostic in report["diagnostics"]:
        if diagnostic["code"] != LINT:
            continue
        sites[Site(LINT, diagnostic["path"], diagnostic["line"],
                   diagnostic["column"]), diagnostic["target"]] += 1
    return run.returncode, report, sites


def compare(root, label, target_args=("--lib", "--bins")):
    status, expected, _ = clippy(root, target_args)
    _, report, actual = whippy(root)
    if status or expected != actual:
        raise ValueError({"case": label, "outcome": report["outcome"],
                          "missed": expected - actual, "extra": actual - expected})
    print(label, expected.total(), "matched", (expected - actual).total(),
          "missed", (actual - expected).total(), "extra")
    return expected


scratch = Path(tempfile.mkdtemp(prefix="module-files.", dir=ROOT))
print(scratch, flush=True)
control = scratch / "controls"
workspace(control)
lock(control)
expected = compare(control, "library and binary targets")
targets = Counter((site.path, target) for (site, target), count in expected.items()
                  for _ in range(count))
required = Counter({("src/external/mod.rs", "control_lib"): 1,
                    ("src/external/mod.rs", "control_bin"): 1})
if targets != required:
    raise ValueError({"unexpected module-file controls": targets})
test_status, test_sites, _ = clippy(control, ("--test", "module_target"))
if test_status or any(target == "module_target" for _, target in test_sites):
    raise ValueError({"unexpected integration-test module lint": test_sites})

pinned_source = Path("corpus/clippy/ui-cargo/module_style/fail_no_mod")
pinned = scratch / "pinned"
shutil.copytree(pinned_source, pinned)
lock(pinned)
pinned_expected = compare(pinned, "pinned UI", ())
if pinned_expected != Counter({(Site(LINT, "src/bad/mod.rs", 1, 1), "fail-no-mod"): 1}):
    raise ValueError({"unexpected pinned primary site": pinned_expected})

unavailable = scratch / "unavailable"
unavailable_workspace(unavailable)
lock(unavailable)
clippy_status, unavailable_sites, compiler_errors = clippy(unavailable, allow_failure=True)
if not clippy_status or unavailable_sites or compiler_errors["unavailable_module"] == 0:
    raise ValueError({"expected unresolved generated source": compiler_errors,
                      "sites": unavailable_sites})
_, unavailable_report, _ = whippy(unavailable)
if not any(diagnostic["code"] == "read"
           and diagnostic["path"] == "src/build/generated.rs"
           for diagnostic in unavailable_report["diagnostics"]):
    raise ValueError({"missing explicit unavailable-source diagnostic":
                      unavailable_report["diagnostics"]})
print("generated unavailable module: read diagnostic present")
