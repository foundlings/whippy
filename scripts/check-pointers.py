"""Compare pointer and size diagnostics on original sources without executing them."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

CASES = {
    "cmp_null": ("p == std::ptr::null()", "p == q", "p == std::ptr", "warning"),
    "zero_ptr": ("0usize as *const u16", "4usize as *const u16", "0usize as", "warning"),
    "ptr_eq": ("p as usize == q as usize", "p == q", "p as usize", "warning"),
    "ptr_offset_with_cast": ("p.wrapping_offset(n as isize)", "p.wrapping_add(n)", "p.wrapping_offset", "warning"),
    "zst_offset": ("z.wrapping_add(n)", "p.wrapping_add(n)", "z.wrapping_add", "error"),
    "cast_slice_from_raw_parts": (
        "std::slice::from_raw_parts(p, n) as *const [u16]",
        "std::ptr::slice_from_raw_parts(p, n)",
        "std::slice::from_raw_parts", "warning",
    ),
    "size_of_ref": ("std::mem::size_of_val(&r)", "std::mem::size_of_val(r)", "std::mem::size_of_val", "warning"),
    "size_of_in_element_count": (
        "p.wrapping_add(n * std::mem::size_of::<u16>())",
        "p.wrapping_add(n / std::mem::size_of::<u16>())",
        "n * std::mem", "error",
    ),
    "crosspointer_transmute": (
        "std::mem::transmute::<*const usize, usize>(w)",
        "std::mem::transmute::<usize, isize>(n)",
        "std::mem::transmute", "warning",
    ),
}
NAMES = {"clippy::" + name for name in CASES}


def source(positive):
    text = "#![allow(dead_code, unused_variables, unsafe_op_in_unsafe_fn)]\n"
    text += "fn main() {}\n"
    expected = Counter()
    for name, (bad, good, primary, default) in CASES.items():
        lint = "clippy::" + name
        witnesses = [
            ("normal", bad if positive else good, None, default if positive else None),
            ("quiet", good, None, None),
            ("allowed", bad, "allow", None),
            ("denied", bad, "deny", "error"),
        ]
        if name == "crosspointer_transmute":
            witnesses.append((
                "integer_to_pointer",
                "std::mem::transmute::<usize, *const usize>(n.wrapping_add(1))",
                None,
                None,
            ))
        for label, expr, attribute, level in witnesses:
            if attribute:
                text += f"#[{attribute}({lint})]\n"
            text += f"unsafe fn {name}_{label}(p: *const u16, q: *const u16, "
            text += "z: *const (), n: usize, r: &u16, w: *const usize) {\n"
            line = f"    let _ = {expr};\n"
            if level:
                expected[Finding(lint, "main.rs", text.count("\n") + 1,
                                 line.index(primary) + 1, level)] += 1
            text += line + "}\n"
    return text, expected


def main():
    with TemporaryDirectory() as temporary:
        directory = Path(temporary)
        root = package(directory)
        versions = []
        for state in (True, False):
            text, expected = source(state)
            reference = driver(directory, text, NAMES)
            require("pinned driver locations and levels", expected, locations(reference))
            versions.append((text, check(root, text, NAMES, reference)))
        edits(root, *versions)
    print("Pointer controls matched the pinned driver and served edit reversal.")


if __name__ == "__main__":
    main()
