"""Reconcile the Nagz default eligibility input with the pinned release inventory."""
import argparse
from pathlib import Path
import re

INVENTORY = Path("docs/nagz-inventory.md")
NAMES = Path("crates/whippy/src/nagz_default_eligible.rs")
ROW = re.compile(r"^\| `((?:clippy::)?[a-z0-9_]+)` \| (?:yes|no) \| yes \|$", re.MULTILINE)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    heading = "## Lint names\n"
    _, separator, table = INVENTORY.read_text().partition(heading)
    if not separator:
        raise ValueError("missing lint inventory")
    names = ROW.findall(table)
    if len(names) != 184 or len(set(names)) != len(names):
        raise ValueError("unexpected pinned release inventory")
    generated = "&[\n" + "".join(f'    "{name}",\n' for name in sorted(names)) + "]\n"
    if args.write:
        NAMES.write_text(generated)
    elif NAMES.read_text() != generated:
        raise ValueError("Nagz default eligibility drifted from the pinned inventory")


if __name__ == "__main__":
    main()
