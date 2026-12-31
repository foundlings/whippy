#!/usr/bin/env python3
"""Check exact while_let_on_iterator header suggestions in captured JSON diagnostics."""
from __future__ import annotations

import argparse
import json
from pathlib import Path

EXPECTED = {
    (14, 9, 40): "for _ in self.by_ref()",
    (20, 5, 40): "for value in iter",
    (22, 5, 44): "for value in retained.by_ref()",
}
CODE = "clippy::while_let_on_iterator"


def read(path: Path) -> list[dict[str, object]]:
    rows: list[dict[str, object]] = []
    for line in path.read_text().splitlines():
        if line.strip():
            value = json.loads(line)
            if isinstance(value, dict) and isinstance(value.get("code"), dict) and value["code"].get("code") == CODE:
                rows.append(value)
    return rows


def groups(rows: list[dict[str, object]]) -> dict[tuple[int, int, int], tuple[str | None, str | None, str]]:
    found: dict[tuple[int, int, int], tuple[str | None, str | None, str]] = {}
    for row in rows:
        if row.get("level") not in ("warning", "error"):
            continue
        spans = row.get("spans", [])
        primary = next((span for span in spans if span.get("is_primary")), None)
        suggestion = next(
            (span for child in row.get("children", []) for span in child.get("spans", [])
             if span.get("suggested_replacement") is not None),
            None,
        )
        if primary is None:
            continue
        key = (primary["line_start"], primary["column_start"], primary["column_end"])
        found[key] = (
            suggestion.get("suggested_replacement") if suggestion else None,
            suggestion.get("suggestion_applicability") if suggestion else None,
            row["level"],
        )
    return found


def check(path: Path, severity: str) -> list[str]:
    found = groups(read(path))
    errors: list[str] = []
    if set(found) != set(EXPECTED):
        errors.append(f"{path}: expected locations {sorted(EXPECTED)}, found {sorted(found)}")
    for key, replacement in EXPECTED.items():
        actual = found.get(key)
        expected = (replacement, "MachineApplicable", severity)
        if actual != expected:
            errors.append(f"{path}: {key} expected {expected!r}, found {actual!r}")
    return errors


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--warn", type=Path, required=True)
    parser.add_argument("--deny", type=Path, required=True)
    parser.add_argument("--allow", type=Path, required=True)
    args = parser.parse_args()
    errors = check(args.warn, "warning") + check(args.deny, "error")
    allowed = groups(read(args.allow))
    if allowed:
        errors.append(f"{args.allow}: allow profile must have no diagnostics, found {sorted(allowed)}")
    if errors:
        print("while_let_on_iterator edit control failed:")
        print("\n".join(f"- {error}" for error in errors))
        return 1
    print("while_let_on_iterator matched all three exact MachineApplicable edits in warn and deny; allow was silent")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
