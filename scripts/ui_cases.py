"""Pair each upstream UI expectation with its primary compiler location."""
from collections import Counter, defaultdict
import json
from pathlib import Path
import re

from oracle import Site

ROOT = Path("corpus/clippy")
MESSAGES = {
    "this pattern matching can be expressed using `matches!`": "equatable_if_let",
    "this function marked with `#[test]` is outside a `#[cfg(test)]` module": "tests_outside_test_module",
    "this function has too many arguments": "too_many_arguments",
    "indexing may panic": "indexing_slicing",
    "this argument is passed by value, but not consumed in the function body": "needless_pass_by_value",
}


def annotations(source):
    targets = defaultdict(list)
    last = None
    for number, text in enumerate(source.splitlines(), 1):
        marker = re.search(r"//~(?:\[r64bit\])?([\^v|]*)\s+(?:clippy::)?(\w+)(?:: (.*))?", text)
        if not marker or marker[2] == "HELP" or (marker[1], marker[2]) == ("|", "NOTE"):
            continue
        direction, name, message = marker.groups()
        if direction != "|":
            last = number - direction.count("^") + direction.count("v")
        if not last:
            raise ValueError(f"orphan annotation {text}")
        if name == "ERROR":
            name = MESSAGES[message]
        targets[last].append("clippy::" + name)
    return targets


def locations(stderr):
    for item in re.split("(?=^error)", stderr, flags=re.MULTILINE):
        if not item.startswith("error") or item.startswith(("error: aborting due to ",
                                                             "error: could not compile ")):
            continue
        span = re.match(r"error: (.*)\n\s*--> (.+):(\d+):(\d+)\n", item)
        if not span:
            raise ValueError(item[:120])
        yield span[1], span[2], int(span[3]), int(span[4])


def source_path(path):
    return path.removesuffix(".stderr").removesuffix(".r64bit") + ".rs"


def case(path, root=ROOT):
    output = (root / path).read_text()
    if path.startswith("ui-cargo/"):
        names = set(re.findall(r"`-D (clippy::[a-z-]+)`", output))
        if len(names) != 1:
            raise ValueError(f"ambiguous Cargo case {path}")
        lint = names.pop().replace("-", "_")
        for _, file, line, column in locations(output):
            yield Site(lint, str(Path(path).parent / file), line, column)
        return
    source = source_path(path)
    labels = annotations((root / source).read_text())
    # Multi-span arm diagnostics can annotate the second arm. Only a single
    # lint across the entire fixture permits matching by count alone.
    names = {name for items in labels.values() for name in items}
    if len(names) == 1:
        lint = names.pop()
        spans = list(locations(output))
        if len(spans) != sum(map(len, labels.values())):
            raise ValueError(f"annotation count mismatch in {source}")
        for _, file, line, column in spans:
            if file != "tests/" + source:
                raise ValueError(f"unexpected location {file}")
            yield Site(lint, source, line, column)
        return
    for message, file, line, column in locations(output):
        if file != "tests/" + source or not labels[line]:
            raise ValueError(f"unmatched diagnostic in {path} at {file}:{line}: {message}")
        yield Site(labels[line].pop(0), source, line, column)
    remaining = {key: items for key, items in labels.items() if items}
    if remaining:
        raise ValueError(f"unmatched annotations in {path}: {remaining}")


def read_cases():
    return [site for path in json.loads((ROOT / "blobs.json").read_text())
            if path.endswith(".stderr") for site in case(path)]


if __name__ == "__main__":
    sites = read_cases()
    if Site("clippy::unwrap_used", "ui/unwrap_expect_used.rs", 26, 5) not in sites:
        raise ValueError("missing positive control")
    print(json.dumps(Counter(site.lint for site in sites), indent=2, sort_keys=True))
