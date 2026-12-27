"""Create a disposable, dependency-free syntax workspace for upstream fixtures."""
from collections import defaultdict
import json
from pathlib import Path
import shutil

from ui_cases import ROOT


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
        if path.name == "Cargo.toml":
            members.add(str(path.parent))
        if path.suffix == ".rs" and path.parts[0] != "ui-cargo":
            sources[str(path.parent)].append(path)
    for directory, files in sources.items():
        members.add(directory)
        manifest = ["[package]", f'name = "fixture-{Path(directory).name}"',
                    'version = "0.1.0"', 'edition = "2024"', "autobins = false"]
        for path in files:
            harness = "//@compile-flags: --test" in (root / path).read_text()
            manifest.extend(["", "[[test]]" if harness else "[[bin]]",
                             f'name = "{path.stem}"', f'path = "{path.name}"',
                             "test = true" if harness else "test = false"])
        (root / directory / "Cargo.toml").write_text("\n".join(manifest) + "\n")
    (root / "Cargo.toml").write_text(
        '[workspace]\nresolver = "3"\nmembers = ' + json.dumps(sorted(members)) + "\n")
