"""Attribute whole upstream outputs or preserve a reason for leaving them out."""
from collections import Counter, defaultdict
from dataclasses import dataclass
from enum import Enum
from pathlib import Path
import re

from oracle import Site
from ui_cases import annotations, case, source_path


class State(str, Enum):
    INDEXED = "indexed"
    INTERNAL = "internal"
    REVISION = "unsupported revision"
    MISSING = "missing source"
    INVALID_LOCATION = "invalid location"
    MESSAGE = "unmapped message"
    UNKNOWN_LINT = "unknown label"
    MISMATCH = "annotation or path mismatch"
    AMBIGUOUS = "ambiguous attribution"
    COMPILER = "coded compiler error"
    UNLOCATED = "unlocated diagnostic"
    WARNING = "warning present"
    EMPTY = "no diagnostic header"


@dataclass(frozen=True)
class Record:
    path: str
    state: State
    errors: int
    warnings: int
    sites: tuple[Site, ...] = ()


HEADER = re.compile(r"^(error|warning)(\[[^\]\n]+\])?: (.*)$", re.MULTILINE)
FOOTER = re.compile(r"aborting due to .*|could not compile .*|\d+ warnings? emitted")
PRIMARY = re.compile(r"^\s*--> (.+):(\d+):(\d+)\s*$", re.MULTILINE)

# Same-line annotations do not encode columns. Check the message as well
# when a different order would change the multiset of locations.
TITLES = {
    "clippy::indexing_slicing": r"(?:indexing|slicing) may panic",
    "clippy::out_of_bounds_indexing": r"range is out of bounds|index is out of bounds",
    "clippy::eq_op": r"equal expressions as operands to `.+`",
    "clippy::cast_sign_loss": r"casting `.+` to `.+` may lose the sign of the value",
}


def columns_agree(sites, headers):
    lines = defaultdict(list)
    for site, header in zip(sites, headers, strict=True):
        lines[site.path, site.line].append((site, header[3]))
    for group in lines.values():
        if len({s.column for s, _ in group}) == 1 or len({s.lint for s, _ in group}) == 1:
            continue
        if not all(s.lint in TITLES and re.fullmatch(TITLES[s.lint], text)
                   for s, text in group):
            return False
    return True


def marked_lines(source, line, block):
    """Accept secondary markers only within the exact contiguous source excerpt."""
    next_line = line
    started = False
    for text in block.splitlines():
        if text.startswith(("help:", "note:", "warning:", "error:")):
            break
        if re.fullmatch(r"LL \|(?: .*)?", text):
            if not 1 <= next_line <= len(source) or source[next_line - 1] != text[5:]:
                break
            started = True
            next_line += 1
        elif started and re.match(r"^\s*\| +\^", text):
            yield next_line - 1


def annotations_agree(text, sites, blocks):
    labels = Counter((name, line) for line, names in annotations(text).items() for name in names)
    missing = []
    for site, block in zip(sites, blocks, strict=True):
        key = site.lint, site.line
        if labels[key]:
            labels[key] -= 1
        else:
            missing.append((site, block))
    if missing:
        source = text.splitlines()
        for site, block in missing:
            matches = {line for line in marked_lines(source, site.line, block)
                       if labels[site.lint, line]}
            if len(matches) != 1:
                return False
            labels[site.lint, matches.pop()] -= 1
    return labels.total() == 0


def inspect_output(root, path, catalog, files):
    text = (root / path).read_text()
    headers = [h for h in HEADER.finditer(text) if not FOOTER.fullmatch(h[3])]
    errors = sum(h[1] == "error" for h in headers)
    warnings = len(headers) - errors

    def row(state, sites=()):
        return Record(path, state, errors, warnings, sites)

    if path.startswith("ui-internal/"):
        return row(State.INTERNAL)
    if not headers:
        return row(State.EMPTY)
    if warnings:
        return row(State.WARNING)
    if any(h[2] for h in headers):
        return row(State.COMPILER)
    cargo = path.startswith("ui-cargo/")
    source = source_path(path)
    if not cargo and source not in files:
        return row(State.REVISION if "." in Path(path).stem else State.MISSING)
    stops = [h.start() for h in headers[1:]] + [len(text)]
    blocks = [text[h.end():end] for h, end in zip(headers, stops, strict=True)]
    for block in blocks:
        primary = PRIMARY.match(block)
        if not primary:
            return row(State.UNLOCATED)
        if not int(primary[2]) or not int(primary[3]):
            return row(State.INVALID_LOCATION)
    try:
        sites = tuple(case(path, root))
    except KeyError:
        return row(State.MESSAGE)
    except ValueError:
        return row(State.AMBIGUOUS if cargo else State.MISMATCH)
    if len(sites) != len(headers) or any(site.path not in files for site in sites):
        return row(State.MISMATCH)
    if any(site.lint not in catalog for site in sites):
        return row(State.UNKNOWN_LINT)
    if not columns_agree(sites, headers):
        return row(State.AMBIGUOUS)
    if not cargo and not annotations_agree((root / source).read_text(), sites, blocks):
        return row(State.MISMATCH)
    return row(State.INDEXED, sites)
