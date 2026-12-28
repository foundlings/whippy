"""Index reference occurrences without running upstream tests or the scanner."""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path

from clippy_tree import CACHE, ROOT, INDEX, decode, selected, verify
from oracle import Site
from ui_cases import read_cases
from ui_reference import Record, State, inspect_output

OUTPUT = ROOT / "references.jsonl"
REPORT = Path("docs/clippy-references.md")


def inventory():
    files = decode(INDEX.read_text())
    catalog = Path("docs/clippy-catalog.md").read_text()
    names = {row.split("`")[1] for row in catalog.splitlines() if row.startswith("| `clippy::")}
    if len(names) != 832:
        raise ValueError("expected the pinned Clippy inventory")
    return files, names


def build():
    files, names = inventory()
    verify(CACHE, files)
    return [inspect_output(CACHE, path, names, files)
            for path in sorted(files) if path.endswith(".stderr")]


def encode(rows):
    for row in rows:
        sources = defaultdict(list)
        for site in row.sites:
            sources[site.path].append([site.lint, site.line, site.column])
        data = dict(output=row.path, state=row.state.value, errors=row.errors,
                    warnings=row.warnings, sources=sources)
        yield json.dumps(data, sort_keys=True, separators=(",", ":")) + "\n"


def load_index():
    rows = []
    for line in OUTPUT.read_text().splitlines():
        data = json.loads(line)
        sites = tuple(Site(lint, path, number, column)
                      for path, values in data["sources"].items()
                      for lint, number, column in values)
        rows.append(Record(data["output"], State(data["state"]),
                           data["errors"], data["warnings"], sites))
    if OUTPUT.read_text() != "".join(encode(rows)):
        raise ValueError("noncanonical Clippy reference index")
    return rows


def validate(rows):
    files, names = inventory()
    if [r.path for r in rows] != sorted(p for p in files if p.endswith(".stderr")):
        raise ValueError("missing, duplicated or unordered Clippy output")
    subset = selected((ROOT / "blobs.json").read_text(), files)
    scored = []
    for row in rows:
        if any(type(n) is not int or n < 0 for n in (row.errors, row.warnings)):
            raise ValueError(f"invalid counts for {row.path}")
        if row.state is State.INDEXED:
            if not row.sites or row.errors != len(row.sites) or row.warnings:
                raise ValueError(f"partial reference {row.path}")
        elif row.sites:
            raise ValueError(f"unexpected reference in {row.path}")
        for site in row.sites:
            if site.lint not in names or site.path not in files or not site.path.endswith(".rs"):
                raise ValueError(f"unknown source or label {site}")
            if any(type(v) is not int or v < 1 for v in (site.line, site.column)):
                raise ValueError(f"invalid location {site}")
        if row.path in subset:
            scored.extend(row.sites)
    if Counter(scored) != Counter(read_cases()):
        raise ValueError("selected reference locations changed")
    return scored


def report(rows):
    all_sites = [site for row in rows for site in row.sites]
    names = {site.lint for site in all_sites}
    yield "# Clippy reference locations"
    yield ""
    yield (f"The [full test inventory](clippy-suite.md) has {len(rows)} stderr files. "
           f"The [index](../{OUTPUT}) attributes {len(all_sites)} primary locations to "
           f"{len(names)} distinct Clippy lint names. These are expected diagnostics. "
           "See [measured results](measurements.md#retained-locations-and-independent-replay) "
           "for actual Whippy matches on the selected inputs.")
    yield ""
    yield "| Classification | Files | Errors | Warnings | Indexed occurrences |"
    yield "| --- | ---: | ---: | ---: | ---: |"
    for state in [*State, None]:
        group = [r for r in rows if state is None or r.state is state]
        if not group:
            continue
        label = state.value if state else "Total"
        yield (f"| {label} | {len(group)} | {sum(r.errors for r in group)} | "
               f"{sum(r.warnings for r in group)} | {sum(len(r.sites) for r in group)} |")
    yield ""
    yield ("Each line describes one output and its non-summary diagnostic counts. The sources "
           "map stores repeated triples of lint name, one-based line and column. All indexed "
           "locations have error severity in the upstream test harness. Default levels in the "
           "[driver catalog](clippy-catalog.md) can differ.")
    yield ""
    yield ("The index uses [Clippy test annotations](https://doc.rust-lang.org/clippy/development/"
           "adding_lints.html#testing) and the [ui_test marker rules](https://github.com/oli-obk/"
           "ui_test#supported-comment-annotations). A marked secondary line must match the "
           "displayed source excerpt. Different lints at different columns on one line require "
           "independent message checks. A Cargo case needs one unambiguous driver lint and "
           "recorded source paths. A supported 64-bit revision keeps its own output identity.")
    yield ""
    yield ("Any unresolved diagnostic excludes the entire file. The classification gives one "
           "reason per excluded file. These counts include compiler messages and internal tests. "
           "Neither a missing stderr file nor an unindexed output certifies a quiet input.")
    yield ""
    yield ("Run `python3 scripts/clippy_index.py --check` offline to validate the release "
           "inventory, names, path membership, multiplicity and the selected case comparison. "
           "Run `python3 scripts/clippy_suite.py --fetch` once, then "
           "`python3 scripts/clippy_index.py --verify` to reconstruct every record offline "
           "from the complete verified suite. Use `--write` to regenerate both files.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--write", action="store_true")
    action.add_argument("--check", action="store_true")
    action.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    rows = build() if args.write else load_index()
    scored = validate(rows)
    if args.verify and "".join(encode(build())) != OUTPUT.read_text():
        raise ValueError("reference index differs from verified release inputs")
    markdown = "\n".join(report(rows)) + "\n"
    if args.write:
        OUTPUT.write_text("".join(encode(rows)))
        REPORT.write_text(markdown)
    elif REPORT.read_text() != markdown:
        raise ValueError(f"stale {REPORT}")
    print(len(rows), "outputs,", sum(len(r.sites) for r in rows), "indexed occurrences,",
          len(scored), "selected")


if __name__ == "__main__":
    main()
