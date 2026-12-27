import unittest
from captures import parse_capture, identify, Commit
from oracle import Site

SAMPLE = """command: cargo clippy --all-targets -p demo
candidate base sha: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
child output: present

error: unused import: `Path`
 --> src/lib.rs:1:5
  |
1 | use std::path::Path;
  |     ^^^^^^^^^^^^^^^
  |
  = note: `-D unused-imports` implied by `-D warnings`

error: arithmetic operation that can potentially result in unexpected side-effects
 --> src/lib.rs:2:1
  |
2 | -amount
  | ^^^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#arithmetic_side_effects
  = note: requested on the command line with `-D clippy::arithmetic-side-effects`

error[E0062]: duplicate
 --> src/lib.rs:3:1

error: could not compile `demo` (lib) due to 3 previous errors
"""


class Captures(unittest.TestCase):
    def test_normalize_once_and_keep_location(self):
        evidence = parse_capture(SAMPLE)
        self.assertEqual(evidence.base, "b"*40)
        self.assertEqual(evidence.findings, [Site("unused_imports", "src/lib.rs", 1, 5),
                                             Site("clippy::arithmetic_side_effects", "src/lib.rs", 2, 1)])
        self.assertEqual(evidence.compiler, 1)

    def test_require_unique_source_match_at_recorded_base(self):
        evidence = parse_capture(SAMPLE)
        good = Commit("g", evidence.base, "one", 10)
        bad = Commit("x", evidence.base, "two", 11)
        foreign = Commit("y", "c"*40, "three", 11)
        future = Commit("z", evidence.base, "four", 20)
        def source(commit, path):
            self.assertEqual(path, "src/lib.rs")
            return ["use std::path::Path;", "other" if commit == "x" else "-amount"]
        self.assertEqual(identify(evidence, [good, bad, foreign, future], 15, source), [good])
        self.assertEqual(identify(evidence, [bad], 15, source), [])
        self.assertEqual(identify(evidence, [good, future], 22, source), [good, future])

    def test_relative_module_path_and_multiline_marker(self):
        text = SAMPLE.replace("src/lib.rs", "src/cases/../lib.rs").replace("2 | -amount", "2 | /         -amount")
        ev = parse_capture(text)
        self.assertEqual(ev.lines["src/lib.rs", 2], "-amount")
        with self.assertRaises(ValueError):
            parse_capture(SAMPLE.replace("src/lib.rs", "../outside.rs"))

    def test_unclassified_is_an_error(self):
        with self.assertRaises(ValueError):
            parse_capture(SAMPLE.replace("error[E0062]", "error"))


if __name__ == "__main__":
    unittest.main()
