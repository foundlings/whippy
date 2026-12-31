"""Compare crate-root special module names with the pinned Rust drivers."""
from collections import Counter
import json
from pathlib import Path
import subprocess
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require

LINT = "special_module_name"
NAMES = {LINT}
ROOT = Path("src/root.rs")

BASE = '''#![allow(dead_code)]
#![warn(special_module_name)]
mod lib; // site: warn
mod main; // site: warn
mod ordinary;
mod outer;
mod external;
#[cfg(any())]
mod disabled;
mod inline { mod lib {} }
fn main() {}
'''
PATH_OVERRIDE = '''#![allow(dead_code)]
#![warn(special_module_name)]
#[path = "custom.rs"] mod lib;
mod main; // site: warn
fn main() {}
'''
CONDITIONAL_PATH = '''#![allow(dead_code)]
#![warn(special_module_name)]
#[cfg_attr(all(), path = "custom.rs")] mod lib;
#[cfg_attr(any(), path = "unused.rs")] mod main; // site: warn
fn main() {}
'''
CFG_DISABLED = '''#![allow(dead_code)]
#![warn(special_module_name)]
#[cfg(any())]
mod lib;
mod main; // site: warn
fn main() {}
'''
ALLOW = '''#![allow(dead_code)]
#![warn(special_module_name)]
#[allow(special_module_name)] mod lib; // site: warn
mod main; // site: warn
fn main() {}
'''
EXPECT = '''#![allow(dead_code)]
#![warn(special_module_name)]
#[expect(special_module_name)] mod lib; // site: warn
mod main; // site: warn
fn main() {}
'''
CRATE_ALLOW = '''#![allow(dead_code)]
#![allow(special_module_name)]
mod lib;
mod main;
fn main() {}
'''
CRATE_EXPECT = CRATE_ALLOW.replace("#![allow(special_module_name)]",
                                   "#![expect(special_module_name)]")
DENY = '''#![allow(dead_code)]
#![deny(special_module_name)]
mod lib; // site: deny
mod main; // site: deny
fn main() {}
'''

CASES = (
    (BASE, {"src/lib.rs": "", "src/main.rs": "", "src/ordinary.rs": "",
     "src/outer.rs": "mod main;\n", "src/outer/main.rs": "",
     "src/external.rs": "mod lib;\n", "src/external/lib.rs": "",
     "src/disabled.rs": "", "src/inline/lib.rs": ""}),
    (PATH_OVERRIDE, {"src/custom.rs": "", "src/main.rs": ""}),
    (CONDITIONAL_PATH, {"src/custom.rs": "", "src/main.rs": ""}),
    (CFG_DISABLED, {"src/main.rs": ""}),
    (ALLOW, {"src/lib.rs": "", "src/main.rs": ""}),
    (EXPECT, {"src/lib.rs": "", "src/main.rs": ""}),
    (CRATE_ALLOW, {"src/lib.rs": "", "src/main.rs": ""}),
    (CRATE_EXPECT, {"src/lib.rs": "", "src/main.rs": ""}),
    (DENY, {"src/lib.rs": "", "src/main.rs": ""}),
)


def expected_sites(source, path=ROOT):
    expected = Counter()
    for line_number, line in enumerate(source.splitlines(), 1):
        if "// site:" not in line:
            continue
        declaration = line.index("mod ")
        level = "error" if "deny" in line.partition("// site:")[2] else "warning"
        expected[Finding(LINT, str(path), line_number,
                         declaration + 1, level)] += 1
    return expected


def write_files(directory, source, files, target=ROOT):
    (directory / target).parent.mkdir(parents=True, exist_ok=True)
    (directory / target).write_text(source)
    for relative, text in files.items():
        path = directory / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)


def rustc_driver(directory, source, files, edition, target=ROOT):
    directory.mkdir(parents=True, exist_ok=True)
    write_files(directory, source, files, target)
    process = subprocess.run(
        ["rustc", f"--edition={edition}", "--crate-name=control", "--emit=metadata",
         "--error-format=json", "--out-dir", str(directory), str(target)],
        timeout=180, capture_output=True, cwd=directory,
    )
    findings = Counter()
    inputs = {Path(target): str(target)}
    inputs.update({Path(name): name for name in files})
    for message in map(json.loads, process.stderr.splitlines()):
        code = message["code"]
        if code and code["code"] in NAMES:
            primary, = [span for span in message["spans"] if span["is_primary"]]
            emitted_path = Path(primary["file_name"])
            filename = inputs.get(emitted_path)
            if filename is None:
                filename = next((label for path, label in inputs.items()
                                 if emitted_path.as_posix().endswith(path.as_posix())), None)
            if filename is None:
                raise ValueError(primary)
            site = Finding(code["code"], filename, primary["line_start"],
                           primary["column_start"], message["level"])
            findings[(site, message["message"])] += 1
        elif message["level"] == "error" and not message["message"].startswith("aborting due to "):
            raise ValueError(message)
    if process.returncode != int(any(site.level == "error" for site, _ in findings)):
        raise ValueError(("rustc status", process.returncode))
    return findings


def configure_package(root, edition):
    package(root.parent, edition=edition)
    manifest = root / "Cargo.toml"
    manifest.write_text(manifest.read_text().replace('path="main.rs"', 'path="src/root.rs"'))


def main():
    for edition in (2021, 2024):
        with tempfile.TemporaryDirectory(dir="scratch") as temporary:
            folder = Path(temporary).resolve()
            root = folder / "sample"
            configure_package(root, edition)
            for index, (source, files) in enumerate(CASES):
                write_files(root, source, files)
                expected = expected_sites(source)
                rustc = rustc_driver(folder / f"rustc-{index}", source, files, edition)
                clippy_directory = folder / f"clippy-{index}"
                clippy_directory.mkdir(parents=True, exist_ok=True)
                write_files(clippy_directory, source, files)
                clippy = driver(clippy_directory, source,
                                NAMES, test_target=str(ROOT), modules=tuple(files), edition=edition)
                require("pinned rustc locations", expected, locations(rustc))
                require("pinned Clippy-driver locations", expected, locations(clippy))
                require("pinned drivers agree", locations(rustc), locations(clippy))
                for compatibility in (False, True):
                    original = clippy if compatibility else rustc
                    check(root, source, NAMES, original, clippy=compatibility)

            edit_directory = folder / "edit"
            edit_directory.mkdir()
            edit_root = package(edit_directory, edition=edition)
            before = '''#![allow(dead_code)]\n#![warn(special_module_name)]\nmod lib; // site: warn\nfn main() {}\n'''
            after = before.replace("mod lib; // site: warn", "mod library;")
            reverted = before
            edit_files = {"lib.rs": "", "library.rs": ""}
            states = []
            for source in (before, after, reverted):
                write_files(edit_root, source, edit_files, target=Path("main.rs"))
                original = driver(edit_root, source, NAMES, test_target="main.rs",
                                  modules=tuple(edit_files), edition=edition)
                require("served edit original", expected_sites(source, Path("main.rs")),
                        locations(original))
                for compatibility in (False, True):
                    expected = (driver(edit_root, source, NAMES, test_target="main.rs",
                                       modules=tuple(edit_files), edition=edition)
                                if compatibility else rustc_driver(
                                    edit_root, source, edit_files, edition, target=Path("main.rs")))
                    require("edit driver locations", expected_sites(source, Path("main.rs")),
                            locations(expected))
                    report = check(edit_root, source, NAMES, expected, clippy=compatibility)
                    states.append((compatibility, source, report))
            for compatibility in (False, True):
                edits(edit_root,
                      *((source, report) for selected, source, report in states
                        if selected == compatibility),
                      clippy=compatibility)


if __name__ == "__main__":
    main()
