"""Generate locked, dependency-free Rust fixtures. Only local path edges are used."""
import json
from pathlib import Path
import subprocess

PROVIDER = """fn private() -> u8 { 11 }
pub fn get() -> Option<u8> { Some(private()) }
"""

CUSTOM = """fn private() -> u8 { 12 }
pub struct Wrapped(u8);
impl Wrapped { pub fn unwrap(self) -> u8 { self.0 } }
pub fn get() -> Wrapped { Wrapped(private()) }
"""

STATES = {
    "cold": PROVIDER,
    "idle": PROVIDER,
    "whitespace": "\n" + PROVIDER,
    "private_body": "\n" + PROVIDER.replace("11", "12"),
    "public_signature": "\n" + CUSTOM,
    "revert": PROVIDER,
}
# Observation mode includes written type paths and tail expression type/unit
# evidence even for literal returns. Unwrap and expect add receiver queries.
PUBLIC_RETURN = ("exported_function", "builtin_type_path", "result_return", "type", "unit")
PUBLIC_CALL = PUBLIC_RETURN + ("type", "definition", "unwrap_in_result", "literal_extraction")
_PRIVATE = ("single_call_fn", "builtin_type_path", "type", "unit")
# The provider calls private() and names Option, so the alias threshold is
# part of its question. Wrapped instead adds a tuple field and an inherent method.
PROVIDER_QUERIES = _PRIVATE + PUBLIC_RETURN + ('{"large_result_alias": 128}', "forgotten_value")
WRAPPED_QUERIES = _PRIVATE + PUBLIC_RETURN + (
    "dormant_tuple_item", "same_name_method", "exported_function", "result_return",
    "type", "unit", "forgotten_value")
DATABASE_QUERIES = PROVIDER_QUERIES + PUBLIC_RETURN


def question_rows(report):
    """Preserve structured parameters in the hashable per-file census."""
    evidence = json.loads(report)["evidence"]
    for rows in evidence.values():
        for row in rows:
            want = row["ask"]["want"]
            if isinstance(want, dict):
                row["ask"]["want"] = json.dumps(want, sort_keys=True)
    return evidence


INDEPENDENT = "#![deny(clippy::unwrap_used)]\npub fn read(x: Option<u8>) -> u8 { x.unwrap() }\n"
USER = "#![deny(clippy::unwrap_used)]\npub fn read() -> u8 { provider::get().unwrap() }\n"


def positive(value):
    parsed = int(value)
    if parsed < 1:
        raise ValueError("expected a positive count")
    return parsed


def member(root, name, source, *, provider=False, modules=0):
    package = root / name
    (package / "src").mkdir(parents=True)
    dependency = '\n[dependencies]\nprovider = { path = "../provider" }\n' if provider else ""
    (package / "Cargo.toml").write_text(
        f'[package]\nname="{name}"\nversion="0.1.0"\nedition="2024"\n' + dependency)
    declarations = []
    for i in range(modules):
        declarations.append(f"pub mod part{i};\n")
        (package / "src" / f"part{i}.rs").write_text(
            f"pub fn read_{i}() -> u8 {{ crate::read() }}\n")
    output = package / "src/lib.rs"
    output.write_text(source + "".join(declarations))
    return output


def generate(root: Path, consumers: int, modules: int):
    if consumers < 1 or modules < 0:
        raise ValueError("invalid workspace geometry")
    root.mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\nresolver="3"\nmembers=["provider", "independent", "user*"]\n')
    base = member(root, "provider", PROVIDER)
    # A test-only module exercises independent cache invalidation inside its package.
    member(root, "independent", INDEPENDENT + "#[cfg(test)]\nmod checks;\n")
    (root / "independent/src/checks.rs").write_text(
        '#![deny(clippy::expect_used)]\npub fn check(x: Option<u8>) -> u8 { x.expect("unit") }\n')
    for i in range(consumers):
        member(root, f"user{i}", USER, provider=True, modules=modules)
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True, timeout=120)
    return base


def require_disk_census(sizes):
    """PUBLIC has two exported functions. Only the test graph sees checks.rs."""
    normal = [len(DATABASE_QUERIES), len(PUBLIC_CALL), len(PUBLIC_CALL)]
    expected = {"normal": sorted(normal), "test": sorted([*normal, len(PUBLIC_CALL)])}
    actual = {mode: sorted(counts) for mode, counts in sizes.items()}
    if actual != expected:
        raise ValueError(("disk cold", "shard census", expected, actual))
