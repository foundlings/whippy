"""Guard the decisions where an upstream source review found divergent cases."""
from collections import Counter
from pathlib import Path
import tempfile

from rule_controls import Finding, check, driver, edits, locations, package, require


def site(name, line, column, level="warning"):
    return Finding("clippy::" + name, "main.rs", line, column, level)


COMMA = site("possible_missing_comma", 44, 10, "error")
MAIN = [
    site("single_component_path_imports", 6, 5),
    site("empty_line_after_outer_attr", 12, 1),
    site("repr_packed_without_abi", 21, 1),
    site("bad_bit_mask", 26, 5, "error"),
    site("bad_bit_mask", 29, 5, "error"),
    site("let_and_return", 38, 5),
    site("redundant_static_lifetimes", 40, 24),
    site("redundant_static_lifetimes", 41, 15),
    COMMA,
]
HANDLER = [site("empty_loop", 9, 5)]
BOUNDS = [site("out_of_bounds_indexing", 4, 13, "error")]
NAMES = {finding.lint for finding in MAIN + HANDLER + BOUNDS}


def pair(label, original, changed, before, after):
    with tempfile.TemporaryDirectory(dir="scratch") as folder:
        directory = Path(folder).resolve()
        root = package(directory)
        initial = driver(directory, original, NAMES)
        edited = driver(directory, changed, NAMES)
        require(label + " initial driver", Counter(before), locations(initial))
        require(label + " edited driver", Counter(after), locations(edited))
        print(label, "pinned primary sites", len(before), "edited", len(after), flush=True)
        cold = check(root, original, NAMES, initial, messages=True)
        fresh = check(root, changed, NAMES, edited, messages=True)
        check(root, original, NAMES, initial, messages=True, clippy=True)
        edits(root, (original, cold), (changed, fresh))


def shifts():
    pointer = """#![allow(unconditional_panic)]
fn main() {
    let values = [1, 2, 3, 4];
    let _ = values[1 << 3];
    let _ = values[1usize << 1];
}
"""
    pair("pointer shifts", pointer, pointer.replace("<< 3", "<< 1"), BOUNDS, [])
    rows = ["#![allow(dead_code, clippy::identity_op, clippy::erasing_op)]"]
    before, after = [], []
    for width in (8, 16, 32, 64):
        bit = 1 << (width - 1)
        mask = f"(({bit}u{width} << 1) >> 1)"
        rows += [f"fn check_{width}(x: u{width}) {{",
                 f"    let _ = x & ({mask} ^ {bit}) == 0;",
                 f"    let _ = x & {mask} == 1;",
                 "}"]
        before.append(site("bad_bit_mask", len(rows) - 1, 13, "error"))
        after.append(site("bad_bit_mask", len(rows) - 2, 13, "error"))
    rows.append("fn main() {}")
    original = "\n".join(rows) + "\n"
    pair("typed shifts", original, original.replace("== 0;", "== 1;"), before, before + after)


def fixtures():
    directory = Path("corpus/decision-guards")
    handler = (directory / "handler.rs").read_text()
    pair("handler", handler, handler.replace("fn idle() -> ! {\n    loop {}",
                                            "fn idle() -> ! {\n    loop { core::hint::spin_loop(); }"),
         HANDLER, [])
    original = (directory / "main.rs").read_text()
    changed = (original.replace("1.73", "1.74").replace("        && b,", "            && b,")
               .replace("^ 128)) == 0", "^ 128)) == 1"))
    after = [finding for finding in MAIN if finding != COMMA]
    after.extend([site("repr_packed_without_abi", 18, 1), site("bad_bit_mask", 23, 5, "error")])
    pair("decision guards", original, changed, MAIN, after)


if __name__ == "__main__":
    fixtures()
    shifts()
    print("native and Clippy primary sites, levels, messages and served reversals matched")
