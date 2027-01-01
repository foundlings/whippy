"""Encode and summarize a broad Clippy UI comparison."""
from collections import Counter
import json
from pathlib import Path

from clippy_tree import PIN, ROOT
from ui_scan import compare

RESULTS = ROOT / "scan.jsonl"
REPORT = Path("docs/clippy-scan.md")


def encode(runs):
    header = dict(suite=PIN, names=runs[0]["names"])
    rows = [header, *({k: v for k, v in run.items() if k != "names"} for run in runs)]
    return "".join(json.dumps(r, separators=(",", ":"), sort_keys=True) + "\n" for r in rows)


def decode_runs(data):
    header, *runs = map(json.loads, data.splitlines())
    if header["suite"] != PIN or header["names"] != sorted(set(header["names"])):
        raise ValueError("unexpected release or registry")
    return [dict(r, names=header["names"]) for r in runs]


def by_lint(sites):
    counts = Counter()
    for site, count in sites.items():
        counts[site.lint] += count
    return counts


def table(lines, title, counts):
    lines.extend(["", f"## {title}", "", "| Kind | Count |", "| --- | ---: |"])
    for key, count in sorted(counts.items(), key=lambda x: (-x[1], x[0])):
        lines.append(f"| `{key}` | {count} |")


def summarize(expected, runs):
    score = compare(expected, runs)
    tools = set(runs[0]["names"])
    names = {s.lint for s in expected}
    files = {s.path for s in expected}
    counts = [score.matches, score.levels, score.missed, score.failed, score.extra]
    if sum(counts[:-1], Counter()) != Counter(expected):
        raise ValueError("incorrect expectation accounting")
    if sum(c.total() for c in (score.matches, score.levels, score.extra)) != sum(
            len(run.get("sites", [])) for run in runs):
        raise ValueError("incorrect observation accounting")
    totals = [by_lint(c) for c in counts]
    registered = sorted(names & tools)
    missing = names - tools
    outcomes = Counter((r["status"], r["outcome"]) for r in runs)
    requirements = sum((Counter(r["requirements"]) for r in runs), Counter())
    lines = [
        "# Ordinary Clippy UI scan",
        "",
        "Run `python3 scripts/scan_ui.py --verify` with the [verified suite](clippy-suite.md) and",
        "release binaries. Use `--scan` for a fresh comparison without changing the record.",
        "Use `--write` to update the record after reviewing differences. The normal gate",
        "runs `--check` to reconcile the checked-in [observations](../corpus/clippy/scan.jsonl)",
        "with the [reference index](clippy-references.md). It does not repeat this scan.",
        "",
        f"Whippy inspected {len(files):,} sources with {len(expected):,} indexed occurrences from",
        f"{len(names)} distinct Clippy names. {len(registered)} names are registered in this build",
        f"and {len(missing)} are untracked. Untracked names account for {score.untracked.total():,}",
        "of the unmatched occurrences on completed scans.",
        "",
        "| Exact starts and levels | Wrong level | Unmatched | Failed input | Extra |",
        "| ---: | ---: | ---: | ---: | ---: |",
        "| " + " | ".join(f"{c.total():,}" for c in counts) + " |",
        "",
        "Match by tool code, relative source path, line, column and error level. Subtract",
        "occurrences one at a time. A shifted location contributes one unmatched and one",
        "extra. A repeated observation needs a separate expectation. A warning at an",
        "otherwise matching site counts once under wrong level. Failed setups and roots",
        "with read or parse failures contribute unobserved expectations. An error reading",
        "an auxiliary module remains visible under other diagnostics.",
        "",
        "## Limits",
        "",
        "Scan the ordinary indexed `ui/` cases in sorted groups of at most 32 using",
        "`whippy --compat=clippy -Dwarnings --message-format=json`. Each file is a target",
        "in a disposable offline locked package. The importer of the pinned",
        "`interior_mutable_const.rs` auxiliary runs separately with that path dependency.",
        "Use edition 2024 unless overridden. Use a test target for an explicit",
        "`--test`, standalone `--cfg test` or `--cfg=test`, or a line whose trimmed text",
        "is `#[test]`. The test target approximates these inputs. Explicit test cfg",
        "still counts as an additional flag because it does not request a harness.",
        "Keep other compiler flags, auxiliary crates, additional modules, revision selection, target filters",
        "and specialized Cargo or TOML projects outside the model. No build scripts,",
        "procedural macros, driver or upstream test commands run on these sources.",
        "",
        "An unmatched or extra site can reflect a fixture requirement, a gap in a rule",
        "or an indexing problem. A matching start says nothing about end spans, messages",
        "or fixes. Keep the [smaller controlled comparison](measurements.md#retained-locations-and-independent-replay)",
        "for regression checks. Raw JSON and stderr stay under the printed scratch directory.",
    ]
    table(lines, "Batches by exit status and outcome",
          Counter({f"{code} {name}": n for (code, name), n in outcomes.items()}))
    unavailable = Counter(r["failure"] for r in runs if r["outcome"] == "failed" for _ in r["paths"])
    by_source = Counter(s.path for s in score.failed.elements())
    if unavailable:
        table(lines, "Setup failures by code", unavailable)
    if by_source:
        table(lines, "Unobserved expectations by failed source", by_source)
    table(lines, "Sources with omitted requirements", requirements)
    table(lines, "Other diagnostics by code", score.other)
    table(lines, "Reported configuration gaps by kind", score.gaps)
    lines.extend(["", "## Occurrences by lint", "",
                  "| Clippy name | Registered | Exact | Wrong level | Unmatched | Failed | Extra |",
                  "| --- | --- | ---: | ---: | ---: | ---: | ---: |"])
    for name in sorted(names | set(totals[-1])):
        cells = [f"`{name}`", "yes" if name in tools else "no", *(str(t[name]) for t in totals)]
        lines.append("| " + " | ".join(cells) + " |")
    return "\n".join(lines) + "\n"
