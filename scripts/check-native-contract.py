"""Require an additive contract, independent pack members and fail-closed admission."""
import os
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
    result = subprocess.run([host, "--contracts", pack], text=True, capture_output=True, check=True)
    assert result.stdout.splitlines() == [
        "old host rejected required contract",
        "pack::first file 1 demo::style eligible",
        "pack::second workspace 2 demo::correctness protected",
        "missing export, wrong layout, unknown capability, inconsistent rules refused before scan",
    ], result.stdout

if __name__ == "__main__":
    main()
