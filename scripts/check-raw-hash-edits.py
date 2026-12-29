"""Compare grouped delimiter deletions with the pinned Clippy driver."""

from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import tempfile

from edit_observations import compare_served
from rule_controls import BINARY, package, require

LINT = "clippy::needless_raw_string_hashes"
SOURCE = r'''#![warn(clippy::needless_raw_string_hashes)]
fn main() {
    let _ = r##"C:\work"##;
    let _ = r###"an embedded \" quote"###;
    let _ = r####"a quote followed by hashes: "##"####;
    let _ = br###"C:\work"###;
    let _ = r###"minimum hashes: "##"###;
}
'''


def reference_groups(directory):
    source = directory / "main.rs"
    source.write_text(SOURCE)
    proc = subprocess.run(["clippy-driver", "--edition=2024", "--emit=metadata", "--error-format=json",
                           "--out-dir", directory, source], timeout=180, capture_output=True, check=True)
    groups = Counter()
    for message in map(json.loads, proc.stderr.splitlines()):
        if (message.get("code") or {}).get("code") != LINT:
            continue
        for child in message["children"]:
            edits = tuple((Path(s["file_name"]).name, s["line_start"], s["column_start"],
                           s["line_end"], s["column_end"], s["suggested_replacement"],
                           s["suggestion_applicability"])
                          for s in child["spans"] if s["suggested_replacement"] is not None)
            if edits:
                groups[edits] += 1
    return groups


def observed_groups(report):
    return Counter(
        tuple((edit["path"], edit["line"], edit["column"], edit["end_line"],
               edit["end_column"], edit["replacement"], group["applicability"])
              for edit in group["edits"])
        for row in report["diagnostics"] if row["code"] == LINT
        for group in row.get("suggestions", ())
    )


def scan(root, cache):
    process = subprocess.run([BINARY, root, "--compat=clippy", "--message-format=json"],
                             capture_output=True, timeout=180, check=True,
                             env=dict(os.environ, CARGO_NET_OFFLINE="true", WHIPPY_CACHE_DIR=str(cache)))
    return json.loads(process.stdout)


with tempfile.TemporaryDirectory(dir="scratch") as folder:
    directory = Path(folder).resolve()
    expected = reference_groups(directory)
    require("two-part suggestions per line", Counter({3: 1, 4: 1, 5: 1, 6: 1}),
            Counter(group[0][1] for group in expected.elements() if len(group) == 2))
    root = package(directory)
    source = root / "main.rs"
    source.write_text(SOURCE)
    cache = directory / "cache"
    report = scan(root, cache)
    require("primary control lines", Counter({3: 1, 4: 1, 5: 1, 6: 1}),
            Counter(row["line"] for row in report["diagnostics"] if row["code"] == LINT))
    require("exact grouped delimiter edits", expected, observed_groups(report))
    if scan(root, cache) != report:
        raise ValueError("warm suggestion report differed from cold scan")
    edited = SOURCE.replace(r'r##"C:\work"##', r'r"C:\work"')
    source.write_text(edited)
    clean = scan(root, directory / "clean-cache")
    require("edited suggestion groups",
            Counter({group: count for group, count in expected.items() if group[0][1] != 3}),
            observed_groups(clean))
    compare_served(BINARY, root, directory / "served-cache", source,
                   [(SOURCE, report), (edited, clean), (SOURCE, report)], clippy=True)
    if (root / "target").exists():
        raise ValueError("unexpected inspected build output")
    print("Four multipart suggestions match the pinned driver and served edit reversal.")
