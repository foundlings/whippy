"""Check manual_pop_if against both original pinned UI inputs and served edits."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, locations, package, require

NAME = "clippy::manual_pop_if"
FIXTURES = (
    Path("corpus/clippy/ui/manual_pop_if.rs"),
    Path("corpus/clippy/ui/manual_pop_if_unfixable.rs"),
)


def changed_once(source):
    original = "vec.last().is_some_and(|x| *x > 2)"
    replacement = "vec.is_empty()"
    changed = source.replace(original, replacement, 1)
    if changed == source:
        raise ValueError("expected original positive control to edit")
    return changed


with TemporaryDirectory(dir="scratch") as directory:
    base = Path(directory).resolve()
    root = package(base)
    for fixture in FIXTURES:
        source = fixture.read_text()
        original = driver(base, source, [NAME])
        require(f"pinned sites in {fixture.name}",
                28 if fixture.name == "manual_pop_if.rs" else 17,
                locations(original).total())
        changed = changed_once(source)
        changed_reference = driver(base, changed, [NAME])
        require(f"edited site count in {fixture.name}",
                locations(original).total() - 1, locations(changed_reference).total())
        for clippy in (False, True):
            original_report = check(root, source, [NAME], original,
                                    messages=True, clippy=clippy)
            changed_report = check(root, changed, [NAME], changed_reference,
                                   messages=True, clippy=clippy)
            edits(root, (source, original_report), (changed, changed_report),
                  clippy=clippy)
        print(f"{fixture.name}: exact pinned locations, both profiles and served reversal")
