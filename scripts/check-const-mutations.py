"""Compare a reversible sequence of partial const edits with clean scans."""
from pathlib import Path
from tempfile import TemporaryDirectory

from ordered_controls import compare
from rule_controls import edits, package

LINT = "clippy::missing_const_for_fn"


def functions():
    for i, ty in enumerate("u8 i8 u16 i16 u32 i32 u64 i64 u128 i128 usize isize".split()):
        visibility = ("", "pub ", "pub(crate) ")[i % 3]
        for op, label in (("+", "sum"), ("-", "diff"), ("*", "product")):
            yield f"{visibility}fn {label}_{ty}(x: {ty}) -> {ty} {{ x {op} 2{ty} }}"
    for size in (1, 2, 5, 20):
        for index in sorted({0, size - 1}):
            yield f"fn pick_{size}_{index}<A: Copy>(a:[A;{size}usize])->A {{ a[{index}usize] }}"


def snapshot(folder, root, stride):
    lines = []
    source = [f"#![warn({LINT})]"]
    for line, function in enumerate(functions(), 2):
        if stride and line % stride == 0:
            function = function.replace("fn ", "const fn ", 1)
        else:
            lines.append(line)
        source.append(function)
    source.append("fn main() {}")
    text = "\n".join(source) + "\n"
    report = compare(folder, root, LINT, text, lines, companions=0,
                     applicability="MachineApplicable" if lines else None, clippy=True)
    return text, report


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        folder = Path(temporary).resolve()
        root = package(folder)
        states = [snapshot(folder, root, stride) for stride in (0, 2, 3, 1)]
        edits(root, *states, *reversed(states[:-1]), clippy=True)
