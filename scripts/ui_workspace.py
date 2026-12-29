"""Create a disposable locked workspace for upstream fixtures."""
from collections import defaultdict
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from ui_cases import ROOT
from ui_targets import compiler_flags, test_target


DEPENDENCIES = {
    "ui": [
        'extern_fake_libc = { path = "auxiliary/extern_fake_libc" }',
        'interior_mutable_const = { path = "auxiliary/interior_mutable_const" }',
        'unnecessary_unwrap_unchecked_helper = { path = "auxiliary/unnecessary_unwrap_unchecked_helper" }',
        'external_consts = { path = "auxiliary/external_consts" }',
        'macro_rules = { path = "auxiliary/macro_rules" }',
        'non_exhaustive_enum = { path = "auxiliary/non_exhaustive_enum" }',
        'proc_macro_attr = { path = "auxiliary/proc_macro_attr" }',
        'proc_macro_suspicious_else_formatting = { path = "auxiliary/proc_macro_suspicious_else_formatting" }',
        'option_helpers = { path = "auxiliary/option_helpers" }',
        'proc_macro_derive = { path = "auxiliary/proc_macro_derive" }',
        'proc_macros = { package = "ui-proc-macros", path = "auxiliary/proc_macros" }',
    ],
    "ui/crashes": [
        'proc_macros = { package = "ui-proc-macros", path = "../auxiliary/proc_macros" }',
    ],
    "ui/empty_line_after": [
        'proc_macro_attr = { path = "../auxiliary/proc_macro_attr" }',
    ],
    "ui-toml/disallowed_macros": [
        'macros = { path = "auxiliary" }',
        'proc_macros = { path = "auxiliary/derive" }',
        'serde = { version = "=1.0.230", features = ["derive"] }',
    ],
    "ui-toml/toml_disallowed_methods": [
        'futures = "=0.3.34"', 'regex = "=1.13.2"',
    ],
    "ui-toml/toml_disallowed_types": [
        'proc-macro2 = "=1.0.109"', 'quote = "=1.0.47"',
        'syn = { version = "=2.0.119", features = ["full"] }',
    ],
}


def prepare(root):
    sources = defaultdict(list)
    members = set()
    for name in json.loads((ROOT / "blobs.json").read_text()):
        path = Path(name)
        if path.suffix not in {".rs", ".toml"}:
            continue
        target = root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / path, target)
        if path.parent == Path("ui/auxiliary"):
            key = path.stem.replace("-", "_")
            package = path.parent / key
            members.add(str(package))
            (root / package).mkdir()
            # The TOML fixtures use a different proc_macros crate.
            package_name = "ui-proc-macros" if key == "proc_macros" else key
            manifest = ["[package]", f'name = "{package_name}"', 'version = "0.1.0"',
                        'edition = "2024"', "[lib]", f'name = "{key}"',
                        f'path = "../{path.name}"', "test = false", "doctest = false"]
            if key.startswith("proc_macro"):
                manifest.append("proc-macro = true")
            if key in {"proc_macro_attr", "proc_macros"}:
                manifest.extend(["[dependencies]", 'quote = "=1.0.47"',
                                 'syn = { version = "=2.0.119", features = ["full"] }'])
            (root / package / "Cargo.toml").write_text("\n".join(manifest) + "\n")
            continue
        if name == "ui-toml/disallowed_macros/auxiliary/proc_macros.rs":
            package = path.parent / "derive"
            members.add(str(package))
            (root / package).mkdir(exist_ok=True)
            (root / package / "Cargo.toml").write_text(
                '[package]\nname = "proc_macros"\nversion = "0.1.0"\nedition = "2024"\n'
                '[lib]\npath = "../proc_macros.rs"\nproc-macro = true\ntest = false\ndoctest = false\n')
            continue
        if name == "ui-toml/disallowed_macros/auxiliary/macros.rs":
            members.add(str(path.parent))
            target.with_name("Cargo.toml").write_text(
                '[package]\nname = "macros"\nversion = "0.1.0"\nedition = "2024"\n'
                '[lib]\npath = "macros.rs"\ntest = false\ndoctest = false\n')
            continue
        if path.name == "Cargo.toml":
            members.add(str(path.parent))
        if path.suffix == ".rs" and path.parts[0] != "ui-cargo":
            sources[str(path.parent)].append(path)
    for directory, files in sources.items():
        members.add(directory)
        manifest = ["[package]", f'name = "fixture-{Path(directory).name}"',
                    'version = "0.1.0"', 'edition = "2024"', "autobins = false"]
        for path in files:
            source = (root / path).read_text()
            harness = test_target(source, compiler_flags(source))
            manifest.extend(["", "[[test]]" if harness else "[[bin]]",
                             f'name = "{path.stem}"', f'path = "{path.name}"',
                             "test = true" if harness else "test = false"])
        if directory in DEPENDENCIES:
            manifest.extend(["", "[dependencies]", *DEPENDENCIES[directory]])
        (root / directory / "Cargo.toml").write_text("\n".join(manifest) + "\n")
    (root / "Cargo.toml").write_text(
        '[workspace]\nresolver = "3"\nmembers = ' + json.dumps(sorted(members)) + "\n")
    shutil.copyfile("corpus/control/ui-Cargo.lock", root / "Cargo.lock")


def check_output(root, output, start):
    """Cargo metadata can restore cached dependencies with their original timestamps."""
    created = [path for path in output.rglob("*")
               if path.suffix in {".rlib", ".rmeta"} and path.stat().st_mtime_ns >= start]
    if created or (root / "target").exists():
        raise ValueError(("unexpected UI build output", created))


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["fetch"], help="populate the Cargo cache for offline tests")
    parser.parse_args()
    Path("scratch").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir="scratch") as directory:
        prepare(Path(directory))
        subprocess.run(["cargo", "fetch", "--locked"], cwd=directory, check=True,
                       env=dict(os.environ, CARGO_TARGET_DIR=str(Path(directory).resolve() / "metadata-output")))
