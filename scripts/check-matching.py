"""Check written patterns against the pinned driver and through served edits."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from nagz_differential import Finding, require
from rule_controls import check, driver, edits, locations, package

SITES = {
    "unnested_or_patterns": ("Some(1) | Some(3)", "Some(1 | 3)"),
    "wildcard_in_or_patterns": ("0 | _", "_"),
    "unneeded_wildcard_pattern": ("_, .., last", ".., last"),
    "match_like_matches_macro": ("match n", "matches!(n, 2 | 4)"),
    "match_as_ref": ("match o", "o.as_ref()"),
    "match_result_ok": ("if let Some(v) = r.ok()", "if let Ok(v) = r"),
    "manual_let_else": ("let v = if let", "let Some(v) = o else { return 0 };"),
    "redundant_pattern_matching": ("Ok(_) = r", "r.is_ok()"),
    "toplevel_ref_arg": ("ref v: u8", "v: &u8"),
}
NAMES = {"clippy::" + name for name in SITES}

CASES = {
    "unnested_or_patterns": (
        "fn subject(o: Option<u8>) -> bool { if let Some(1) | Some(3) = o { return true; } false }",
        "fn subject(o: Option<u8>) -> bool { if let Some(1 | 3) = o { return true; } false }",
    ),
    "wildcard_in_or_patterns": (
        "fn subject(n: u8) -> u8 { match n { 0 | _ => 4 } }",
        "fn subject(n: u8) -> u8 { match n { _ => 4 } }",
    ),
    "unneeded_wildcard_pattern": (
        "fn subject((_, .., last): (u8, u8, u8)) -> u8 { last }",
        "fn subject((.., last): (u8, u8, u8)) -> u8 { last }",
    ),
    "match_like_matches_macro": (
        "fn subject(n: u8) -> bool { match n { 2 | 4 => true, _ => false } }",
        "fn subject(n: u8) -> bool { matches!(n, 2 | 4) }",
    ),
    "match_as_ref": (
        "fn subject(o: Option<u8>) -> Option<u8> { let result = match o { Some(ref v) => Some(v), None => None }; result.copied() }",
        "fn subject(o: Option<u8>) -> Option<u8> { let result = o.as_ref(); result.copied() }",
    ),
    "match_result_ok": (
        "fn subject(r: Result<u8, ()>) -> u8 { if let Some(v) = r.ok() { v } else { 0 } }",
        "fn subject(r: Result<u8, ()>) -> u8 { if let Ok(v) = r { v } else { 0 } }",
    ),
    "manual_let_else": (
        "fn subject(o: Option<u8>) -> u8 { let v = if let Some(v) = o { v } else { return 0 }; v }",
        "fn subject(o: Option<u8>) -> u8 { let Some(v) = o else { return 0 }; v }",
    ),
    "redundant_pattern_matching": (
        "fn subject(r: Result<u8, ()>) -> bool { if let Ok(_) = r { return true; } false }",
        "fn subject(r: Result<u8, ()>) -> bool { if r.is_ok() { return true; } false }",
    ),
    "toplevel_ref_arg": (
        "fn subject(ref v: u8) -> u8 { *v }",
        "fn subject(v: &u8) -> u8 { *v }",
    ),
}


def source(changed):
    lines = ["#![allow(dead_code, unreachable_patterns)]", "fn main() {}"]
    expected = Counter()
    for name, (positive, negative) in CASES.items():
        lint = "clippy::" + name
        for level in ("warn", "deny", "allow", "quiet"):
            severity = {"warn": "warning", "deny": "error"}.get(level)
            body = negative if changed or level == "quiet" else positive
            lines.extend((f"mod {name}_{level} {{",))
            if level != "quiet":
                lines.append(f"#[{level}({lint})]")
            lines.append(body)
            if severity and not changed:
                marker, _ = SITES[name]
                expected[Finding(lint, "main.rs", len(lines), body.index(marker) + 1,
                                 severity)] += 1
            lines.append("}")
    return "\n".join(lines) + "\n", expected


def main():
    with TemporaryDirectory(prefix="whippy-matching-") as folder:
        directory = Path(folder)
        root = package(directory)
        snapshots = []
        for changed in (False, True):
            rust, expected = source(changed)
            reference = driver(directory, rust, NAMES)
            require("pinned Clippy primary locations and levels", expected, locations(reference))
            snapshots.append((rust, check(root, rust, NAMES, reference)))
        original, changed = snapshots
        edits(root, original, changed)
    print("Nine matching rules agree on primary sites, levels and served edits")


if __name__ == "__main__":
    main()
