"""Original controls for parsing and comparing black-box output."""
from collections import Counter
from pathlib import Path
import unittest

from nagz_differential import Finding, check_binary, parse_nagz, parse_whippy, require

WARNING = "warning: sample\n  --> src/lib.rs:2:9\n  = note: `clippy::print_stdout`\n\n"
SUMMARY = "files=1 cache_hits=0 findings=1 threads=1 cache_load_ms=0 total_ms=1\n"
SITE = Finding("clippy::print_stdout", "src/lib.rs", 2, 9, "warning")


class Differential(unittest.TestCase):
    def test_valid_and_quiet(self):
        self.assertEqual(parse_nagz(0, WARNING, SUMMARY), Counter([SITE]))
        self.assertEqual(parse_nagz(0, "", SUMMARY.replace("findings=1", "findings=0")), Counter())
        self.assertEqual(parse_whippy(3, '{"outcome":"incomplete","diagnostics":[]}'), Counter())
        require("same", Counter([SITE, SITE]), Counter([SITE, SITE]))

    def test_explicit_multi_file_count(self):
        summary = SUMMARY.replace("files=1", "files=2")
        self.assertEqual(parse_nagz(0, WARNING, summary, files=2), Counter([SITE]))
        with self.assertRaises(ValueError):
            parse_nagz(0, WARNING, summary)

    def test_diagnostic_drift_is_visible(self):
        for actual in ([], [SITE, SITE], [SITE, SITE._replace(line=4)], [SITE._replace(column=8)],
                       [SITE._replace(level="error")], [SITE._replace(path="src/main.rs")],
                       [SITE._replace(lint="clippy::print_stderr")]):
            with self.subTest(actual=actual), self.assertRaises(ValueError):
                require("changed", Counter([SITE]), Counter(actual))

    def test_broken_process_output_never_passes_as_quiet(self):
        for code, output, summary in (
            (0, "", ""), (0, "", SUMMARY), (0, WARNING * 2, SUMMARY),
            (0, WARNING + "unknown", SUMMARY), (1, WARNING, SUMMARY),
            (0, WARNING, SUMMARY.replace("files=1", "files=0")),
            (0, WARNING.replace("warning:", "error:"), SUMMARY),
            (0, WARNING.replace("2:9", "2:"), SUMMARY),
        ):
            with self.subTest(output=output, summary=summary), self.assertRaises(ValueError):
                parse_nagz(code, output, summary)
        for code, output in ((3, ""), (0, '{}'), (2, '{"outcome":"clean","diagnostics":[]}'),
                             (1, '{"outcome":"findings","diagnostics":[]}')):
            with self.subTest(output=output), self.assertRaises(ValueError):
                parse_whippy(code, output)

    def test_wrong_binary_is_rejected_before_use(self):
        with self.assertRaisesRegex(ValueError, "wrong release binary"):
            check_binary(Path(__file__))
