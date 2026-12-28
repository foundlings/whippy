"""Compare direct numeric spellings, lint levels and edited scans with Clippy."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package


MISTYPED = "mistyped_literal_suffixes"
MIXED = "mixed_case_hex_literals"
ZERO = "zero_prefixed_literal"
INCONSISTENT = "inconsistent_digit_grouping"
UNUSUAL = "unusual_byte_groupings"
LARGE = "large_digit_groups"
UNREADABLE = "unreadable_literal"
SEPARATED = "separated_literal_suffix"
UNSEPARATED = "unseparated_literal_suffix"
NAMES = {f"clippy::{name}" for name in (
    MISTYPED, MIXED, ZERO, INCONSISTENT, UNUSUAL, LARGE, UNREADABLE,
    SEPARATED, UNSEPARATED,
)}

CASES = [
    ("9_16", (MISTYPED,)),
    ("451_8", (INCONSISTENT,)),
    ("0o51_16", (MISTYPED,)),
    ("9_128", ()),
    ("0xCaFe_u32", (MIXED, SEPARATED)),
    ("0xCAFE_u32", (SEPARATED,)),
    ("0xCAFEi32", (UNSEPARATED,)),
    ("078", (ZERO,)),
    ("0_0", ()),
    ("05.40", ()),
    ("2_31_950", (INCONSISTENT,)),
    ("2_031_950", ()),
    ("0b01_101_010", ()),
    ("0xF_0D_A3", ()),
    ("0x9_BC_DFE", (UNUSUAL,)),
    ("4_98765_f32", (LARGE, SEPARATED)),
    ("4_9876_f32", (SEPARATED,)),
    ("123456", (UNREADABLE,)),
    ("65432", ()),
    ("0o765432", (UNREADABLE,)),
    ("2.7854e2_16", ()),
    ("2.7854e2_32", (MISTYPED,)),
    ("1.898765", (UNREADABLE,)),
    ("1.234_5678", (INCONSISTENT,)),
    ("1.230_456_8", ()),
    ("2_345.8765", (INCONSISTENT,)),
    ("7.654321e9", (UNREADABLE,)),
    ("7.6543e9", ()),
    ("3.5f64", (UNSEPARATED,)),
    ("3.5_f64", (SEPARATED,)),
]


def source(cases):
    lines = [
        "#![warn(clippy::pedantic, clippy::separated_literal_suffix, clippy::unseparated_literal_suffix)]",
        "fn main() {",
    ]
    expected = Counter()

    def add(token, names, override=None):
        for name in names:
            level = override or ("error" if name == MISTYPED else "warning")
            expected[Finding(f"clippy::{name}", "main.rs", len(lines) + 1, 13, level)] += 1
        lines.append(f"    let _ = {token};")

    for token, names in cases:
        add(token, names)
    lines += ["}", "#[allow(clippy::mixed_case_hex_literals)]", "fn quiet() {"]
    add("0xAbCd", ())
    lines += ["}", "#[deny(clippy::zero_prefixed_literal)]", "fn strict() {"]
    add("065", (ZERO,), "error")
    lines.append("}")
    return "\n".join(lines) + "\n", expected


def compare(root, oracle, cases):
    program, expected = source(cases)
    actual = driver(oracle, program, NAMES)
    require("pinned Clippy numeric sites", expected, locations(actual))
    clean = check(root, program, NAMES, actual, messages=True)
    check(root, program, NAMES, actual, messages=True, clippy=True)
    return program, clean


if __name__ == "__main__":
    with TemporaryDirectory(dir="scratch") as temporary:
        directory = Path(temporary).resolve()
        root = package(directory)
        oracle = directory / "oracle"
        oracle.mkdir()
        original = compare(root, oracle, CASES)
        changed_cases = [
            ("0xCAFE_u32", (SEPARATED,)) if token == "0xCaFe_u32"
            else ("654321", (UNREADABLE,)) if token == "65432"
            else (token, names)
            for token, names in CASES
        ]
        changed = compare(root, oracle, changed_cases)
        edits(root, original, changed)
    print("numeric sites, levels, messages and served reversal agree")
