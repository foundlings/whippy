"""Two loaded rules must see the same typed evidence for a method call."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from rule_controls import BINARY, package

TARGET = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
LIB = {"darwin": "lib{}.dylib", "linux": "lib{}.so", "win32": "{}.dll"}[sys.platform]
RULES = ("fixture_semantic::first", "fixture_semantic::second")


def main():
    library = TARGET / "debug" / LIB.format("whippy_fixture_semantic")
    with TemporaryDirectory(dir="scratch") as directory:
        folder = Path(directory).resolve()
        root = package(folder)
        (root / "main.rs").write_text("fn main() { let value = 2_i32; value.abs(); }\n")
        manifest = folder / "plugins.json"
        manifest.write_text(json.dumps({"libraries": [{
            "path": str(library), "sha256": sha256(library.read_bytes()).hexdigest(),
            "rules": [{"id": name, "level": "warn"} for name in RULES],
        }]}))
        result = subprocess.run(
            [BINARY, root, "--message-format=json", "--plugin-manifest", manifest],
            env=dict(os.environ, WHIPPY_CACHE_DIR=""), timeout=180, capture_output=True, text=True)
        report = json.loads(result.stdout)
        assert result.returncode == 1 and report["outcome"] == "findings", (
            result.returncode, result.stderr, report["diagnostics"])
        assert report["scope"]["parsed_visits"] == 1
        rows = [row for row in report["diagnostics"] if row["code"] in RULES]
        assert sorted(row["code"] for row in rows) == list(RULES), report["diagnostics"]
        assert len({row["message"] for row in rows}) == 1, rows
        assert all(token in rows[0]["message"] for token in ('"i32"', '"abs"')), rows


if __name__ == "__main__":
    main()
