"""Run original single-package controls against Whippy and pinned nagz."""
import argparse
from collections import Counter
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require

CONTROLS = Path("corpus/black-box")
OUTPUT = Path("docs/nagz-comparison.md")
# Each entry pins two independently observed primary columns on the same line.
# Lint spelling, source line, nagz column, Whippy column.
SITES = [
    ("clippy::redundant_field_names", 3, 12, 12),
    ("clippy::redundant_field_names", 3, 24, 24),
    ("clippy::collapsible_if", 6, 5, 5),
    ("clippy::print_stdout", 7, 22, 22),
    ("clippy::print_stderr", 9, 5, 5),
    ("clippy::unwrap_used", 11, 40, 40),
    ("clippy::map_unwrap_or", 12, 43, 43),
    ("clippy::needless_lifetimes", 13, 17, 17),
    ("clippy::too_many_arguments", 14, 8, 1),
    ("clippy::disallowed_methods", 17, 25, 25),
    ("unsafe_code", 20, 1, 1),
    ("clippy::just_underscores_and_digits", 23, 9, 9),
    ("clippy::double_parens", 24, 13, 13),
    ("clippy::almost_complete_range", 25, 13, 13),
    ("clippy::empty_loop", 29, 5, 5),
    ("clippy::collapsible_else_if", 33, 21, 21),
    ("clippy::double_comparisons", 37, 5, 5),
    ("clippy::if_not_else", 41, 5, 5),
    ("clippy::if_same_then_else", 45, 10, 10),
    ("clippy::manual_range_patterns", 49, 19, 19),
    ("clippy::needless_return", 53, 5, 5),
    ("clippy::needless_bool", 57, 5, 5),
    ("clippy::unneeded_wildcard_pattern", 60, 22, 22),
    ("clippy::approx_constant", 64, 25, 25),
    ("clippy::int_plus_one", 65, 35, 35),
    ("clippy::legacy_numeric_constants", 66, 25, 25),
    ("clippy::mixed_case_hex_literals", 67, 22, 22),
    ("clippy::mistyped_literal_suffixes", 68, 26, 26),
    ("clippy::non_ascii_literal", 69, 24, 24),
    ("clippy::needless_raw_string_hashes", 70, 25, 25),
    ("clippy::needless_raw_strings", 71, 25, 25),
    ("clippy::octal_escapes", 72, 27, 27),
    ("clippy::unreadable_literal", 73, 23, 23),
    ("clippy::large_digit_groups", 74, 25, 25),
    ("clippy::modulo_one", 75, 33, 33),
    ("clippy::precedence", 76, 45, 45),
    ("clippy::zero_prefixed_literal", 77, 25, 25),
    ("clippy::allow_attributes_without_reason", 79, 1, 1),
    ("clippy::non_minimal_cfg", 80, 7, 7),
    ("clippy::no_mangle_with_rust_abi", 82, 22, 22),
    ("clippy::needless_arbitrary_self_type", 84, 30, 30),
    ("clippy::borrowed_box", 85, 25, 25),
    ("clippy::struct_excessive_bools", 86, 1, 1),
    ("clippy::println_empty_string", 88, 23, 23),
]


def prepare(root, level):
    (root / "src").mkdir()
    manifest = ['[workspace]', '[package]', 'name = "diagnostics"', 'version = "0.1.0"',
                'edition = "2024"', '[lints.rust]', f'unsafe_code = "{level}"', '[lints.clippy]']
    names = {lint.removeprefix("clippy::") for lint, *_ in SITES if lint.startswith("clippy::")}
    manifest.extend(f'{name} = "{level}"' for name in sorted(names))
    (root / "Cargo.toml").write_text("\n".join(manifest) + "\n")
    (root / "clippy.toml").write_text('disallowed-methods = ["std::env::var"]\n')
    (root / "Cargo.lock").write_text(
        'version = 4\n\n[[package]]\nname = "diagnostics"\nversion = "0.1.0"\n')


def compare(binary, scanner):
    check_binary(binary)
    rows = []
    for level, severity in (("warn", "warning"), ("deny", "error")):
        with tempfile.TemporaryDirectory(dir="scratch") as directory:
            root = Path(directory).resolve()
            prepare(root, level)
            env = dict(os.environ, WHIPPY_CACHE_DIR=str(root / "cache"), CARGO_NET_OFFLINE="true")
            for control in ("shared", "quiet"):
                shutil.copyfile(CONTROLS / f"{control}.rs", root / "src/lib.rs")
                expected = SITES if control == "shared" else []
                reference = subprocess.run([binary, "--threads", "1"], cwd=root, env=env,
                                           capture_output=True, text=True, timeout=30)
                left = parse_nagz(reference.returncode, reference.stdout, reference.stderr)
                require((level, control, "nagz"), Counter(
                    Finding(lint, "src/lib.rs", line, col, severity)
                    for lint, line, col, _ in expected), left)
                scan = subprocess.run([scanner, ".", "--message-format=json"], cwd=root, env=env,
                                      capture_output=True, text=True, timeout=180)
                right = parse_whippy(scan.returncode, scan.stdout)
                require((level, control, "Whippy"), Counter(
                    Finding(lint, "src/lib.rs", line, col, severity)
                    for lint, line, _, col in expected), right)
                if scan.returncode != (1 if expected else 3):
                    raise ValueError(("changed Whippy exit", control, scan.returncode))
                compatible = subprocess.run(
                    [scanner, ".", "--compat=nagz", "--message-format=json"], cwd=root, env=env,
                    capture_output=True, text=True, timeout=180)
                if compatible.returncode != reference.returncode:
                    raise ValueError(("nagz profile exit", control, compatible.returncode))
                with_profile = parse_whippy(compatible.returncode, compatible.stdout, profile=True)
                require((level, control, "nagz profile"), left, with_profile)
                if (root / "target").exists():
                    raise ValueError("unexpected project target directory")
                rows.append(f"| {level} | {control} | {left.total()} | {right.total()} | "
                            f"{(left & right).total()} | {with_profile.total()} | {reference.returncode} | {scan.returncode} | {compatible.returncode} |")
    return "\n".join([
        "# nagz diagnostic comparison", "",
        "Run `python3 scripts/compare-nagz.py PATH_TO_NAGZ --check` with the pinned "
        "[0.1.0 binary](nagz-inventory.md) and release Whippy binaries. "
        "See [setup](measurements.md#nagz-inventory).",
        "", "The [original controls](../corpus/black-box) use one locked package and explicit "
        "Cargo levels. Matches require the same code, path, line, column and severity, "
        "including multiplicity. This comparison excludes diagnostic prose and edits.", "",
        "| Level | Control | nagz | Whippy | Native matches | Profile matches | nagz exit | Native exit | Profile exit |",
        "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |", *rows, "",
        "## Positive locations in src/lib.rs", "",
        "| Lint | nagz | Whippy |", "| --- | --- | --- |",
        *[f"| `{name}` | {line}:{nagz} | {line}:{whippy} |" for name, line, nagz, whippy in SITES],
        "", "For `too_many_arguments`, nagz points at the function name and Whippy at the "
        "start of the declaration. nagz returns success for warnings and quiet scans. "
        "Whippy returns 1 for findings and 3 for an otherwise quiet scan with incomplete coverage. "
        "The `--compat=nagz` column and exit conventions match the reference in these controls. "
        "The profile keeps Whippy coverage and gap reporting.",
        "",
    ])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--whippy", type=Path, default=Path("target/release/whippy"))
    args = parser.parse_args()
    result = compare(args.binary.resolve(), args.whippy.resolve())
    if args.check:
        if result != OUTPUT.read_text():
            raise ValueError("nagz comparison is stale")
        print("verified nagz report")
    else:
        print(result, end="")
