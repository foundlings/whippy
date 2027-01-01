"""Compare pinned index_refutable_slice findings and served reversals."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare, reversal
from rule_controls import driver, package, require

LINT = "clippy::index_refutable_slice"
PINNED = Path("../whippy/scratch/clippy-f000020be5b8b2c7531889d6ddf3d0807440dff1/ui/index_refutable_slice/if_let_slice_binding.rs")


def main():
    source = PINNED.read_text()
    lines = (14, 22, 30, 39, 48, 48, 58, 68, 139, 148)
    changed = source.replace("slice[0]", "slice.len()", 1)
    reversal(LINT, source, lines, changed, lines[1:], applicability="MaybeIncorrect")

    default = """fn f(value: Option<&[u8]>) {\n    if let Some(slice) = value {\n        let _ = slice[0];\n    }\n}\nfn main() {}\n"""
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        require("pinned default silence", Counter(), driver(folder, default, {LINT}))


if __name__ == "__main__":
    main()
