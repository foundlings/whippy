"""Aggregate comparison controls use no filesystem input or project source."""
import io
import json
import unittest
from pathlib import Path

from project_comparison import compare_project


LINT = "clippy::unwrap_used"
CODE = "unused_variables"
MISSING = "clippy::missing"
ROOT = Path("/projects/untitled")


def span(line=1, column=10, *, primary=True, path="src/lib.rs", replacement=None):
    return {"file_name": path, "line_start": line, "column_start": column,
            "is_primary": primary, "line_end": line, "column_end": column + 1,
            "suggested_replacement": replacement}


def diagnostic(code=LINT, *, level="warning", spans=None, children=(), target="lib", test=False):
    return {"reason": "compiler-message", "target": {"name": target}, "profile": {"test": test},
            "message": {"code": {"code": code} if code else None, "level": level,
                        "message": "private company text", "spans": [span()] if spans is None else spans,
                        "children": list(children)}}


def finding(code=LINT, column=10, *, level="warning", target="lib", mode="normal"):
    return dict(code=code, path="src/lib.rs", line=1, column=column, severity=level,
                target=target, mode=mode, message="private company text")


def report(*rows):
    return {"coverage": [{"name": LINT, "status": "partial"}, {"name": CODE, "status": "partial"}],
            "configuration_gaps": [{"kind": "untracked", "name": "do_not_expose"}],
            "diagnostics": rows, "outcome": "findings" if rows else "incomplete"}


def replay(messages, scan, *, finished=True):
    transcript = list(messages)
    if finished is not None:
        transcript.append({"reason": "build-finished", "success": finished})
    return compare_project(io.StringIO("".join(json.dumps(row) + "\n" for row in transcript)), scan, ROOT)


class ProjectComparison(unittest.TestCase):
    def test_levels_and_locations_keep_multiplicity_and_ignore_message_text(self):
        messages = [diagnostic(), diagnostic(), diagnostic(level="error"), diagnostic(MISSING),
                    diagnostic(CODE, spans=[span(path="/projects/untitled/src/lib.rs")])]
        scan = report(finding(), finding(), finding(), finding(CODE, 11))
        result = replay(messages, scan)
        self.assertEqual(result["counts"]["matched"], 2)
        self.assertEqual(result["counts"]["wrong_level"], 1)
        self.assertEqual(result["counts"]["missing"], 2)
        self.assertEqual(result["counts"]["extra"], 1)
        self.assertEqual(result["counts"]["unregistered"], 1)
        self.assertEqual(result["lints"][MISSING]["missing"], 1)
        self.assertEqual(result["lints"][CODE]["missing"], 1)
        self.assertEqual(result["lints"][CODE]["extra"], 1)
        self.assertEqual(replay(reversed(messages), report(*reversed(scan["diagnostics"]))), result)
        for sensitive in ("do_not_expose", "private company text", "src/lib.rs", "untitled"):
            self.assertNotIn(sensitive, json.dumps(result))

    def test_same_start_other_target_or_harness_is_different(self):
        for wrong in (finding(target="other"), finding(mode="test")):
            result = replay([diagnostic()], report(wrong))
            self.assertEqual(result["counts"]["matched"], 0)
            self.assertEqual(result["counts"]["missing"], 1)
            self.assertEqual(result["counts"]["extra"], 1)
        self.assertEqual(replay([diagnostic(test=True)], report(finding(mode="test")))["counts"]["matched"], 1)

    def test_secondary_spans_fixes_and_incomplete_source_are_visible(self):
        message = diagnostic(spans=[span(primary=False), span(), span(column=15)],
                             children=[dict(spans=[span(replacement="secret patch"), span(replacement="")])])
        result = replay([message], report(finding(), dict(code="read")))
        self.assertEqual(result["counts"]["matched"], 1)
        self.assertEqual(result["counts"]["multiple_primary"], 1)
        self.assertEqual(result["counts"]["suggested_edits"], 2)
        self.assertEqual(result["counts"]["missing_edits"], 2)
        self.assertEqual(result["whippy_issues"], {"read": 1})
        self.assertEqual(result["gaps"], {"untracked": 1})
        self.assertNotIn("secret patch", json.dumps(result))

    def test_failures_do_not_become_successful_comparisons(self):
        failed = dict(report(), outcome="failed", diagnostics=[{"code": "worker_exit"}])
        result = replay([diagnostic(None, level="error", spans=[])], failed, finished=False)
        self.assertFalse(result["cargo_success"])
        self.assertEqual(result["whippy_outcome"], "failed")
        self.assertEqual(result["whippy_issues"], {"worker_exit": 1})
        self.assertEqual(result["unlocated"], {"uncoded": 1})
        quiet = replay([], report())
        self.assertEqual(quiet["whippy_outcome"], "incomplete")
        self.assertEqual(quiet["gaps"], {"untracked": 1})
        self.assertNotIn("parity", quiet)
        self.assertEqual(replay([diagnostic()], failed)["counts"]["unobserved"], 1)
        result = replay([diagnostic(spans=[]), diagnostic(spans=[span(path="/unrelated/src/lib.rs")]),
                         diagnostic(spans=[span(path="../secret.rs")])], report())
        self.assertEqual(result["unlocated"], {LINT: 3})
        self.assertEqual(result["counts"]["matched"], 0)

    def test_bad_streams_and_reports_are_rejected(self):
        with self.assertRaises(ValueError):
            replay([], report(), finished=None)
        with self.assertRaises(ValueError):
            replay([dict(reason="build-finished", success=True)], report())
        for damaged in (report(finding(column=0)), report(finding(level="notice")),
                        dict(report(), coverage=[]), dict(report(), outcome="bogus"),
                        dict(report(), outcome="findings"), report(finding(MISSING))):
            with self.subTest(damaged=damaged), self.assertRaises(ValueError):
                replay([], damaged)
        for record in (diagnostic(level="oops"), diagnostic(spans=[span(column=0)]),
                       {"reason": "compiler-message"}, {"reason": "unknown-record"}):
            with self.subTest(record=record), self.assertRaises(ValueError):
                replay([record], report())
        with self.assertRaises(ValueError):
            compare_project(io.StringIO("{source secret"), report(), ROOT)
