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
SELF_LINT = "clippy::self_named_module_files"
ROOT = Path("scratch")
WHIPPY = Path(os.environ.get("WHIPPY", "target/release/whippy")).resolve()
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
#![warn(clippy::self_named_module_files)]

mod external;
#[path = "override/mod.rs"] mod path_override;
#[path = "override/plain.rs"] mod plain;
#[path = "override/branch.rs"] mod override_branch;
mod inline { pub struct Thing; }
#[allow(clippy::mod_module_files)] mod allowed;
#[allow(clippy::self_named_module_files)] mod allowed_branch;

pub fn use_modules() {
    let _ = external::Thing;
    let _ = path_override::Thing;
    let _ = plain::Thing;
    let _ = inline::Thing;
    let _ = allowed::Thing;
    let _ = override_branch::Branch;
    let _ = allowed_branch::Allowed;
}
""")
    write(root, "src/main.rs", """#![warn(clippy::mod_module_files)]
#![warn(clippy::self_named_module_files)]

mod external;

fn main() {
    let _ = external::Thing;
}
""")
    write(root, "src/external/mod.rs", "pub mod inner;\npub struct Thing;\n")
    write(root, "src/external/inner.rs", "pub mod deep;\npub struct Inner;\n")
    write(root, "src/external/inner/deep.rs", "pub mod leaf;\npub struct Deep;\n")
    write(root, "src/external/inner/deep/leaf.rs", "pub struct Leaf;\n")
    write(root, "src/override/mod.rs", "pub struct Thing;\n")
    write(root, "src/override/plain.rs", "pub struct Thing;\n")
    write(root, "src/override/branch.rs", "pub mod inner;\npub struct Branch;\n")
    write(root, "src/override/inner.rs", "pub mod leaf;\npub struct Inner;\n")
    write(root, "src/override/inner/leaf.rs", "pub struct Leaf;\n")
    write(root, "src/allowed/mod.rs", "pub struct Thing;\n")
    write(root, "src/allowed_branch.rs", "pub mod inner;\npub struct Allowed;\n")
    write(root, "src/allowed_branch/inner.rs", "pub struct Inner;\n")
    write(root, "tests/module_target.rs", """#![warn(clippy::mod_module_files)]
#![warn(clippy::self_named_module_files)]

mod target;

#[test]
fn target_module_is_reachable() {
    let _ = target::Thing;
}
""")
    write(root, "tests/target/mod.rs", "pub mod inner;\npub struct Thing;\n")
    write(root, "tests/target/inner.rs", "pub mod deep;\npub struct Inner;\n")
    write(root, "tests/target/inner/deep.rs", "pub struct Deep;\n")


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


def clippy(root, target_args=(), *, allow_failure=False, lint=LINT):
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
    levels = Counter()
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
        if name == lint:
            primary = next(span for span in message["spans"] if span["is_primary"])
            path = Path(primary["file_name"])
            if path.is_absolute():
                path = path.relative_to(root)
            target = record.get("target", {}).get("name", "")
            site = Site(lint, path.as_posix(), primary["line_start"],
                        primary["column_start"])
            sites[site, target] += 1
            levels[site, target, message["level"]] += 1
        elif name.startswith("E"):
            errors[name] += 1
    return run.returncode, sites, levels, errors


def whippy(root, lint=LINT, *, binary=WHIPPY):
    run = subprocess.run(
        [str(binary), str(root), "--message-format=json"],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    report = json.loads(run.stdout)
    if run.returncode != {"clean": 0, "findings": 1, "incomplete": 3}[report["outcome"]]:
        raise ValueError((run.returncode, report["outcome"]))
    sites = Counter()
    levels = Counter()
    for diagnostic in report["diagnostics"]:
        if diagnostic["code"] != lint:
            continue
        site = Site(lint, diagnostic["path"], diagnostic["line"],
                    diagnostic["column"])
        target = diagnostic["target"]
        sites[site, target] += 1
        levels[site, target, diagnostic["severity"]] += 1
    return run.returncode, report, sites, levels


def compare(root, label, target_args=("--lib", "--bins"), lint=LINT):
    status, expected, expected_levels, _ = clippy(root, target_args, lint=lint)
    _, report, actual, actual_levels = whippy(root, lint)
    # The integration target has its own driver invocation and comparison.
    if root == control and lint == SELF_LINT:
        actual = Counter({k: n for k, n in actual.items() if k[1] != "module_target"})
        actual_levels = Counter({k: n for k, n in actual_levels.items() if k[1] != "module_target"})
    if status or expected != actual or expected_levels != actual_levels:
        raise ValueError({"case": label, "outcome": report["outcome"],
                          "missed": expected - actual, "extra": actual - expected,
                          "missed_levels": expected_levels - actual_levels,
                          "extra_levels": actual_levels - expected_levels})
    print(label, expected.total(), "matched", (expected - actual).total(),
          "missed", (actual - expected).total(), "extra", "levels", expected_levels)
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
test_status, test_sites, _, _ = clippy(control, ("--test", "module_target"))
if test_status or any(target == "module_target" for _, target in test_sites):
    raise ValueError({"unexpected integration-test module lint": test_sites})

self_expected = compare(control, "self-named library and binary targets", lint=SELF_LINT)
self_targets = Counter((site.path, target) for (site, target), count in self_expected.items()
                       for _ in range(count))
self_required = Counter({
    ("src/external/inner.rs", "control_lib"): 1,
    ("src/external/inner.rs", "control_bin"): 1,
    ("src/external/inner/deep.rs", "control_lib"): 1,
    ("src/external/inner/deep.rs", "control_bin"): 1,
    ("src/override/inner.rs", "control_lib"): 1,
})
if self_targets != self_required:
    raise ValueError({"unexpected self-named module controls": self_targets})
self_test_status, self_test_sites, self_test_levels, _ = clippy(
    control, ("--test", "module_target"), lint=SELF_LINT)
test_expected = Counter({
    (Site(SELF_LINT, "tests/target/inner.rs", 1, 1), "module_target"): 1,
})
test_clippy_sites = Counter({key: count for key, count in self_test_sites.items()
                             if key[1] == "module_target"})
if self_test_status or test_clippy_sites != test_expected:
    raise ValueError({"unexpected integration-test self-named module lint": self_test_sites})
test_clippy_levels = Counter({key: count for key, count in self_test_levels.items()
                              if key[1] == "module_target"})
expected_test_levels = Counter({
    (Site(SELF_LINT, "tests/target/inner.rs", 1, 1), "module_target", "warning"): 1,
})
if test_clippy_levels != expected_test_levels:
    raise ValueError({"unexpected integration-test severity": test_clippy_levels})
_, original, self_all_sites, self_all_levels = whippy(control, SELF_LINT)
# Naming can be checked with no sibling worker executable.
standalone = scratch / WHIPPY.name
shutil.copy2(WHIPPY, standalone)
_, isolated, _, _ = whippy(control, SELF_LINT, binary=standalone)
worker_gap = {"kind": "worker_missing"}
expected_gaps = original["configuration_gaps"] + [worker_gap]
if isolated != dict(original, configuration_gaps=expected_gaps):
    raise ValueError("standalone module layout report must differ only by the worker_missing gap")
test_site = Site(SELF_LINT, "tests/target/inner.rs", 1, 1)
test_actual = Counter({key: count for key, count in self_all_sites.items()
                       if key[1] == "module_target"})
test_levels = Counter({key: count for key, count in self_all_levels.items()
                       if key[1] == "module_target"})
if test_actual != test_expected or test_levels != Counter({(test_site, "module_target", "warning"): 1}):
    raise ValueError({"integration-test self-named module mismatch":
                      {"expected": test_expected, "actual": test_actual,
                       "levels": test_levels}})

pinned_source = Path("corpus/clippy/ui-cargo/module_style/fail_no_mod")
pinned = scratch / "pinned"
shutil.copytree(pinned_source, pinned)
lock(pinned)
pinned_expected = compare(pinned, "pinned UI", ())
if pinned_expected != Counter({(Site(LINT, "src/bad/mod.rs", 1, 1), "fail-no-mod"): 1}):
    raise ValueError({"unexpected pinned primary site": pinned_expected})

pinned_self_source = Path("corpus/clippy/ui-cargo/module_style/fail_mod")
pinned_self = scratch / "pinned-self"
shutil.copytree(pinned_self_source, pinned_self)
lock(pinned_self)
pinned_self_expected = compare(pinned_self, "pinned self-named UI", (), SELF_LINT)
if pinned_self_expected != Counter({
    (Site(SELF_LINT, "src/bad/inner.rs", 1, 1), "fail-mod"): 1,
    (Site(SELF_LINT, "src/bad/inner/stuff.rs", 1, 1), "fail-mod"): 1,
}):
    raise ValueError({"unexpected pinned self-named primary sites": pinned_self_expected})

unavailable = scratch / "unavailable"
unavailable_workspace(unavailable)
lock(unavailable)
clippy_status, unavailable_sites, _, compiler_errors = clippy(
    unavailable, allow_failure=True)
if not clippy_status or unavailable_sites or compiler_errors["unavailable_module"] == 0:
    raise ValueError({"expected unresolved generated source": compiler_errors,
                      "sites": unavailable_sites})
_, unavailable_report, _, _ = whippy(unavailable)
if not any(diagnostic["code"] == "read"
           and diagnostic["path"] == "src/build/generated.rs"
           for diagnostic in unavailable_report["diagnostics"]):
    raise ValueError({"missing explicit unavailable-source diagnostic":
                      unavailable_report["diagnostics"]})
print("generated unavailable module: read diagnostic present")
