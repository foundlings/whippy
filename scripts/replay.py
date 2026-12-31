"""Exact multiset replay helpers for Clippy primary locations."""
from collections import Counter
from hashlib import sha256
from pathlib import Path

from oracle import compare


def report(expected, actual, names=()):
    return compare(expected, actual, names)


def exact(expected, actual, names=()):
    return all(counts["missed"] == 0 and counts["false"] == 0
               for counts in report(expected, actual, names).values())


def require_exact(expected, actual, names=()):
    differences = {name: counts for name, counts in report(expected, actual, names).items()
                   if counts["missed"] or counts["false"]}
    if differences:
        raise ValueError(f"primary-site replay mismatch: {differences}")
    return report(expected, actual, names)


def validate_holdout(root):
    directory = Path(root) / "corpus" / "holdout"
    source = directory / "itoa-udiv128.rs"
    notice = (directory / "NOTICE.txt").read_text()
    source_digest = sha256(source.read_bytes()).hexdigest()
    expected_source_digest = "d28c1872c37ee2185931babcb20a221b8706a5aa8abc4963419763888023ff17"
    expected_archive_digest = "d75a2a4b1b190afb6f5425f10f6a8f959d2ea0b9c2b1d79553551850539e4674"
    if source_digest != expected_source_digest or expected_source_digest not in notice:
        raise ValueError("holdout source checksum does not match its notice")
    if expected_archive_digest not in notice or "itoa 1.0.14" not in notice:
        raise ValueError("holdout crate provenance is incomplete")
    if "src/udiv128.rs" not in notice or "MIT OR Apache-2.0" not in notice:
        raise ValueError("holdout source path or license is missing")
    for name in ("LICENSE-MIT", "LICENSE-APACHE"):
        if not (directory / name).is_file():
            raise ValueError(f"holdout license text is missing: {name}")
    return source


def validate_arrayvec_holdout(root):
    directory = Path(root) / "corpus" / "holdout" / "arrayvec"
    source = directory / "src"
    notice = (directory / "NOTICE.txt").read_text()
    digest = sha256()
    files = sorted(source.rglob("*.rs"))
    if not files:
        raise ValueError("arrayvec holdout has no Rust source")
    for path in files:
        digest.update(path.relative_to(source).as_posix().encode() + b"\0")
        digest.update(path.read_bytes() + b"\0")
    expected = "8f811cbcddb384bd9c5f8daa15311fca2ac6ddfe53679fc941fcc0a855de832d"
    archive = "47a64a0fd06e123e9e3cf3ad01432af17dcab8185e8023edcf184fe696f9675d"
    if digest.hexdigest() != expected or expected not in notice:
        raise ValueError("arrayvec source-tree checksum does not match its notice")
    if archive not in notice or "arrayvec 0.7.9" not in notice or "src/" not in notice:
        raise ValueError("arrayvec crate provenance is incomplete")
    if "MIT OR Apache-2.0" not in notice:
        raise ValueError("arrayvec license is missing")
    for name in ("LICENSE-MIT", "LICENSE-APACHE"):
        if not (directory / name).is_file():
            raise ValueError(f"arrayvec license text is missing: {name}")
    return source


def mutation_cases():
    from oracle import Site

    first = Site("clippy::integer_division", "udiv128.rs", 38, 27)
    second = Site("clippy::integer_division", "udiv128.rs", 44, 27)
    other = Site("clippy::cast_possible_truncation", "udiv128.rs", 39, 18)
    expected = Counter([first, first, second, other])
    return {
        "exact": (expected, expected),
        "missing_duplicate": (expected, Counter([first, second, other])),
        "extra_duplicate": (expected, expected + Counter([first])),
        "shifted_primary": (expected, Counter([first, first,
                                                  Site(second.lint, second.path,
                                                       second.line + 1, second.column), other])),
        "wrong_lint_same_location": (expected, Counter([first, first,
                                                          Site("clippy::identity_op", second.path,
                                                               second.line, second.column), other])),
    }


def arrayvec_library(scan):
    """Require the exact test-only delta before comparing the normal library."""
    tests = [(row["code"], row["path"], row["line"], row["column"], row["severity"])
             for row in scan["diagnostics"] if row["mode"] == "test"]
    if tests != [("clippy::manual_slice_fill", "src/char.rs", 65, 13, "warning")]:
        raise ValueError(f"unexpected arrayvec test diagnostics: {tests}")
    return dict(scan, diagnostics=[row for row in scan["diagnostics"] if row["mode"] != "test"])
