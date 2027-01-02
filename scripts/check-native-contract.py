"""Require an additive contract, independent pack members and fail-closed admission."""
import os, shutil, json
from tempfile import TemporaryDirectory
from hashlib import sha256
from pathlib import Path
import subprocess
import sys

ROOT = Path.cwd()
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
LIB = {"darwin": "lib{}.dylib", "linux": "lib{}.so", "win32": "{}.dll"}[sys.platform]

def main():
    subprocess.run(["cargo", "build", "--locked", "--offline", "-p", "whippy-fixture-contract",
                    "-p", "whippy-conformance"], check=True)
    host = TARGET / "debug" / ("whippy-conformance.exe" if sys.platform == "win32" else "whippy-conformance")
    pack = TARGET / "debug" / LIB.format("whippy_fixture_contract")
    with TemporaryDirectory(dir="scratch") as temp:
        folder = Path(temp).resolve()
        (folder / "root").mkdir()
        sentinel = folder / "scanned"
        for variant in ["missing", "layout", "unknown", "inconsistent", "valid"]:
            flags = [] if variant == "valid" else ["--features", variant]
            subprocess.run(["cargo", "build", "--locked", "--offline", "-p", "whippy-fixture-contract", *flags], check=True)
            path = folder / LIB.format(variant)
            shutil.copyfile(pack, path)
            entry = {"path": str(path), "sha256": sha256(path.read_bytes()).hexdigest(),
                     "rules": [{"id": "pack::" + key, "level": "warn"} for key in ["first", "second"]]}
            (folder / (variant + ".json")).write_text(json.dumps({"libraries": [entry]}))
            if variant == "valid":
                entry["rules"] = entry["rules"][1:]
                (folder / "alone.json").write_text(json.dumps({"libraries": [entry]}))
        result = subprocess.run([host, "--contracts", pack, folder], text=True, capture_output=True,
                                env=dict(os.environ, WHIPPY_CONTRACT_SENTINEL=str(sentinel)), timeout=60)
        assert not sentinel.exists(), "unexpected native scan"
        assert result.returncode == 0, result.stderr
    assert result.stdout.splitlines() == [
        "old host rejected required contract",
        "pack::first file 1 demo::style eligible",
        "pack::second workspace 2 demo::correctness protected",
        "missing export, wrong layout, unknown capability, inconsistent rules refused before scan",
    ], result.stdout

if __name__ == "__main__":
    main()
