"""Build independent same-target libraries and run both hosts on the same bytes."""
from hashlib import sha256
from pathlib import Path
import os
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
LIB = {"darwin": "lib{}.dylib", "linux": "lib{}.so", "win32": "{}.dll"}[sys.platform]


def build(package, *extra):
    subprocess.run(["cargo", "build", "--locked", "--offline", "-p", package, *extra],
                   cwd=ROOT, check=True, env={**os.environ, "CARGO_TARGET_DIR": str(TARGET)})


def main():
    for name in ["whippy-fixture-good", "whippy-fixture-bad"]:
        build(name)
    plugins = [TARGET / "debug" / LIB.format("whippy_fixture_" + name) for name in ["good", "bad"]]
    digests = [sha256(path.read_bytes()).digest() for path in plugins]
    for minor in [0, 1]:
        build("whippy-conformance", *(["--features", "extension"] if minor else []))
        binary = TARGET / "debug" / ("whippy-conformance.exe" if sys.platform == "win32" else "whippy-conformance")
        result = subprocess.run([binary, *plugins], check=True, capture_output=True, text=True)
        expected = f"v1.{minor} demo::marker 3..7 replace TODO with DONE\nmajor layout capability rejected before scan\nreleased expired panic contained\n"
        if result.stdout != expected or [sha256(path.read_bytes()).digest() for path in plugins] != digests:
            raise AssertionError((expected, result))
        print(result.stdout, end="")
        if minor == 1:
            empty = subprocess.run([binary, "--empty-buffer", *plugins], check=True,
                                   capture_output=True, text=True)
            expected_empty = expected + "empty buffer rejected safely\n"
            if empty.stdout != expected_empty:
                raise AssertionError((expected_empty, empty))
            print("empty buffer rejected safely")


if __name__ == "__main__":
    main()
