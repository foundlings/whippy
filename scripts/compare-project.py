"""Compare saved reports for the same revision. Print aggregate JSON without source paths."""
import argparse
import json
from pathlib import Path
import sys

from project_comparison import compare_project


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cargo", required=True, type=Path, help="Cargo --message-format=json stream")
    parser.add_argument("--whippy", required=True, type=Path, help="one Whippy --message-format=json report")
    parser.add_argument("--root", required=True, type=Path, help="workspace root used for absolute locations")
    args = parser.parse_args()
    try:
        with args.cargo.open(encoding="utf-8") as stream:
            scan = json.loads(args.whippy.read_text(encoding="utf-8"))
            result = compare_project(stream, scan, args.root.resolve())
    except (OSError, ValueError, RecursionError) as error:
        # Source text and local path names do not belong in a shared report.
        print(f"Cannot compare reports ({type(error).__name__}). Check inputs and format.", file=sys.stderr)
        return 2
    print(json.dumps(result, sort_keys=True, separators=(",", ":")))
    counts = result["counts"]
    incomplete = (not result["cargo_success"] or result["whippy_outcome"] in {"failed", "incomplete"}
                  or result["gaps"] or result["unlocated"] or result["whippy_issues"]
                  or any(counts[k] for k in counts if k not in ("matched", "matched_edits", "multiple_primary", "matched_primary_sequences")))
    return int(bool(incomplete))


if __name__ == "__main__":
    sys.exit(main())
