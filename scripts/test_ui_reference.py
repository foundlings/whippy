from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from oracle import Site
from ui_cases import read_cases
from ui_reference import State, inspect_output
from clippy_index import load_index, validate

A = "clippy::indexing_slicing"
B = "clippy::out_of_bounds_indexing"
CODE = "let r = a[0..9];"
MARKED = CODE + " //~ indexing_slicing\n"
SAME = MARKED + "//~| indexing_slicing\n"
MIXED = MARKED + "//~| out_of_bounds_indexing\n"


def error(column=9, line=1, title="slicing may panic"):
    return f"error: {title}\n  --> tests/ui/example.rs:{line}:{column}\n"


class Reference(unittest.TestCase):
    def check(self, source, text, state, suffix=""):
        with TemporaryDirectory() as name:
            root = Path(name)
            (root / "ui").mkdir()
            path = "ui/example.rs"
            (root / path).write_text(source)
            output = f"ui/example{suffix}.stderr"
            (root / output).write_text(text)
            record = inspect_output(root, output, {A, B}, {path, output})
            self.assertEqual(record.state, state)
            if state is not State.INDEXED:
                self.assertFalse(record.sites)
            return record

    def test_multiplicity_and_comments_above_or_below(self):
        row = self.check(SAME, error() * 2, State.INDEXED)
        self.assertEqual(Counter(row.sites), Counter({Site(A, "ui/example.rs", 1, 9): 2}))
        self.assertEqual(row.errors, 2)
        self.check(SAME, error(), State.MISMATCH)
        self.check(MARKED, error() * 2, State.MISMATCH)
        self.check("//~v indexing_slicing\n" + CODE, error(line=2), State.INDEXED)
        self.check(CODE + "\n//~^ indexing_slicing\n", error(), State.INDEXED)
        self.check(CODE + "\n" + MARKED, error(), State.MISMATCH)
        self.check("//~| indexing_slicing\n", error(), State.MISMATCH)

    def test_column_assignment_requires_independent_support(self):
        left = error()
        right = error(column=11, title="range is out of bounds")
        row = self.check(MIXED, left + right, State.INDEXED)
        self.assertEqual([(s.lint, s.column) for s in row.sites], [(A, 9), (B, 11)])
        self.check(MIXED, right + left, State.AMBIGUOUS)
        self.check(MIXED, left + error(column=11, title="unknown"), State.AMBIGUOUS)
        self.check(MIXED, left + error(title="range is out of bounds"), State.INDEXED)
        self.check(MARKED, error(column=0), State.INVALID_LOCATION)
        self.check(MARKED, error(line=0), State.INVALID_LOCATION)

    def test_unscored_outputs_are_explicit(self):
        self.check(MARKED, error(), State.REVISION, ".r32bit")
        self.check(MARKED, error(), State.INDEXED, ".r64bit")
        self.check(CODE + " //~ unknown_label", error(), State.UNKNOWN_LINT)
        self.check(CODE + " //~ ERROR: unsupported", error(), State.MESSAGE)
        self.check(MARKED, error().replace("error:", "error[E0046]:"), State.COMPILER)
        self.check(MARKED, "error: no primary location\n" + error(), State.UNLOCATED)
        row = self.check(MARKED, error() + "warning: test\n  --> tests/ui/example.rs:1:2\n",
                         State.WARNING)
        self.assertEqual((row.errors, row.warnings), (1, 1))
        self.check(MARKED, "error: aborting due to 1 previous error\n", State.EMPTY)
        self.check(MARKED, error().replace("example.rs", "different.rs"), State.MISMATCH)

    def test_index_round_trip_and_selected_cases(self):
        rows = load_index()
        self.assertEqual(len(rows), 1263)
        selected = validate(rows)
        self.assertEqual(Counter(selected), Counter(read_cases()))
        self.assertIn(Site("clippy::match_same_arms", "ui/match_same_arms.rs", 12, 9), selected)
        self.assertIn(Site("clippy::eq_op", "ui/cast.rs", 479, 6), selected)
        with self.assertRaises(ValueError):
            validate(rows[1:])
        with self.assertRaises(ValueError):
            validate(rows + rows[:1])
