"""Aggregate comparison controls use no filesystem input or project source."""
import io
import json
import unittest
from pathlib import Path

from project_comparison import compare_project, require_primary_matches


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
    def test_distinct_sites_leave_the_strict_multiset_and_edits_intact(self):
        message = diagnostic(children=[dict(spans=[span(replacement="x")])])
        result = replay([message, message], report(finding()))
        view = result["distinct"]
        self.assertEqual((view["reference"], view["observed"]), (1, 1))
        self.assertEqual(view["counts"]["matched"], 1)
        self.assertEqual(view["counts"]["missing"], 0)
        self.assertEqual(view["lints"][LINT]["matched"], 1)
        self.assertNotIn("suggested_edits", view["counts"])
        self.assertEqual(result["counts"]["missing_edits"], 2)
        self.assertEqual(result["counts"]["missing"], 1)
        with self.assertRaises(ValueError):
            require_primary_matches(result, 1)
        extra = replay([message], report(finding(), finding()))
        self.assertEqual(extra["distinct"], view)
        self.assertEqual(extra["counts"]["extra"], 1)

    def test_distinct_key_retains_target_mode_level_and_primary_start(self):
        sources = [diagnostic(), diagnostic(level="error"), diagnostic(test=True),
                   diagnostic(target="bin"), diagnostic(CODE), diagnostic(spans=[span(column=12)])]
        found = [finding(), finding(mode="test"), finding(level="error"), finding(CODE),
                 finding(target="bin"), finding(column=11)]
        view = replay(sources * 2, report(*found, *found))["distinct"]
        self.assertEqual((view["reference"], view["observed"]), (6, 6))
        self.assertEqual(view["counts"]["matched"], 5)
        self.assertEqual(view["counts"]["wrong_level"], 0)
        self.assertEqual(view["counts"]["missing"], 1)
        self.assertEqual(view["counts"]["extra"], 1)
        for mismatch in (finding(mode="test"), finding(target="bin")):
            gap = replay([diagnostic()] * 2, report(mismatch))["distinct"]["counts"]
            self.assertEqual((gap["matched"], gap["missing"], gap["extra"]), (0, 1, 1))
        levels = replay([diagnostic()] * 2, report(finding(level="error")))["distinct"]
        self.assertEqual(levels["counts"]["wrong_level"], 1)

    def test_distinct_missing_mode_claims_one_remaining_match(self):
        unknown = diagnostic()
        unknown.pop("profile")
        scan = report(finding(mode="test"), finding())
        result = replay([unknown] * 2, scan)
        self.assertEqual(result["counts"]["matched"], 2)
        counts = result["distinct"]["counts"]
        self.assertEqual((counts["matched"], counts["extra"], counts["unspecified_mode"]), (1, 1, 1))
        both = replay([unknown, diagnostic(), unknown], scan)["distinct"]
        self.assertEqual(both["counts"]["matched"], 2)
        self.assertEqual(both["counts"]["extra"], 0)

    def test_distinct_unavailable_evidence_stays_unobserved(self):
        scan = dict(report(dict(code="read")), outcome="failed")
        result = replay([diagnostic(), diagnostic(), diagnostic(MISSING), diagnostic(spans=[])],
                        scan, finished=False)
        view = result["distinct"]
        self.assertEqual((view["reference"], view["observed"]), (2, 0))
        self.assertEqual(view["counts"]["unobserved"], 2)
        self.assertEqual(view["counts"]["missing"], 0)
        self.assertEqual(view["lints"][MISSING]["unregistered"], 1)
        self.assertEqual(result["counts"]["unobserved"], 3)
        self.assertEqual(result["unlocated"], {LINT: 1})
        self.assertEqual(result["whippy_issues"], {"read": 1})

    def test_holdout_requires_the_complete_primary_multiset_independent_of_edits(self):
        source = diagnostic(children=[dict(spans=[span(replacement="new text")])])
        exact = replay([source], report(finding()))
        self.assertEqual(exact["counts"]["missing_edits"], 1)
        require_primary_matches(exact, 1)
        for result in (replay([source], report()),
                       replay([source, diagnostic()], report(finding())),
                       replay([source], report(finding(), finding())),
                       replay([source], report(finding(level="error"))),
                       replay([source], report(finding(column=11))),
                       replay([source], report(finding()), finished=False),
                       replay([source], report(finding(), dict(code="read"))),
                       replay([], report())):
            with self.subTest(counts=result["counts"]), self.assertRaises(ValueError):
                require_primary_matches(result, 1)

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

    def test_primary_sequences_reject_missing_shifted_and_reordered_companions(self):
        reference = diagnostic(spans=[span(column=column) for column in (10, 12, 14)])

        def observed(columns):
            return dict(finding(), primary_spans=[
                dict(path="src/lib.rs", line=1, column=column, end_line=1, end_column=column + 1)
                for column in columns
            ])

        exact = replay([reference], report(observed([10, 12, 14])))["counts"]
        self.assertEqual(exact["matched_primary_sequences"], 1)
        self.assertEqual(exact["missing_primary_sequences"], 0)
        for wrong in ([10, 12], [10, 13, 14], [10, 14, 12], []):
            with self.subTest(spans=wrong):
                counts = replay([reference], report(observed(wrong)))["counts"]
                self.assertEqual(counts["matched"], 1)
                self.assertEqual(counts["matched_primary_sequences"], 0)
                self.assertEqual(counts["missing_primary_sequences"], 1)
                self.assertEqual(counts["extra_primary_sequences"], int(bool(wrong)))

    def test_multipart_edits_require_ranges_applicability_and_multiplicity(self):
        def part(column):
            return dict(path="src/lib.rs", line=1, column=column, end_line=1,
                        end_column=column + 1, replacement="")

        def output(parts, applicability="MachineApplicable", mode="normal"):
            return dict(finding(mode=mode), suggestions=[dict(applicability=applicability, edits=parts)])

        reference = diagnostic(children=[dict(spans=[
            dict(span(column=column, replacement=""), suggestion_applicability="MachineApplicable")
            for column in (12, 19)
        ])])
        parts = [part(12), part(19)]
        exact = replay([reference], report(output(parts)))["counts"]
        self.assertEqual((exact["matched_edits"], exact["missing_edits"], exact["extra_edits"]), (2, 0, 0))
        for wrong, extra in ((output(parts[:1]), 1),
                             (output([part(13), part(19)]), 2),
                             (output(parts, applicability="MaybeIncorrect"), 2),
                             (output(parts, mode="test"), 2)):
            counts = replay([reference], report(wrong))["counts"]
            self.assertEqual((counts["matched_edits"], counts["missing_edits"], counts["extra_edits"]),
                             (0, 2, extra))
        repeated = replay([reference, reference], report(output(parts)))["counts"]
        self.assertEqual((repeated["matched_edits"], repeated["missing_edits"]), (2, 2))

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

    def test_malformed_fields_cannot_be_silently_treated_as_absent(self):
        for message in ({"code": {}}, {"code": False}, {"spans": {}},
                        {"spans": [span(primary="no")]},
                        {"spans": [span(replacement=1)]}, {"children": {}}):
            record = diagnostic()
            record["message"].update(message)
            with self.subTest(message=message), self.assertRaises(ValueError):
                replay([record], report())
        no_gaps = report()
        del no_gaps["configuration_gaps"]
        for scan in (no_gaps, dict(report(), configuration_gaps={}),
                     dict(report(), outcome="clean"), report(finding("E0063"))):
            with self.subTest(scan=scan), self.assertRaises(ValueError):
                replay([], scan)

    def test_comparison_exposes_partial_coverage_and_unlocated_edit_counts(self):
        message = diagnostic(spans=[span(primary=False, replacement="")])
        result = replay([message], report())
        self.assertEqual(result["unlocated"], {LINT: 1})
        self.assertEqual(result["counts"]["missing_edits"], 1)
        self.assertEqual(result["coverage"], {"partial": 2})

    def test_unspecified_targets_do_not_steal_known_mode_matches(self):
        cargo = diagnostic()
        cargo.pop("profile")
        scan = report(finding(mode="test"), finding(level="error"))
        result = replay([cargo, diagnostic(test=True)], scan)
        self.assertEqual(result["counts"]["matched"], 1)
        self.assertEqual(result["counts"]["wrong_level"], 1)
        self.assertEqual(result["counts"]["unspecified_mode"], 1)

    def test_cli_sanitizes_source_and_refuses_quiet_incomplete_reports(self):
        import subprocess
        import sys
        import tempfile

        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory)
            saved = base / "private-report.json"
            reference = base / "private-control.jsonl"
            command = [sys.executable, Path(__file__).with_name("compare-project.py"),
                       "--cargo", reference, "--whippy", saved, "--root", base]
            saved.write_text(json.dumps(report()))
            reference.write_text(json.dumps(dict(reason="build-finished", success=True)) + "\n")
            quiet = subprocess.run(command, capture_output=True, text=True, timeout=20)
            self.assertEqual(quiet.returncode, 1)
            self.assertEqual(json.loads(quiet.stdout)["whippy_outcome"], "incomplete")
            self.assertNotIn("do_not_expose", quiet.stdout)
            complete = dict(report(), outcome="clean", configuration_gaps=[],
                            coverage=[{"name": LINT, "status": "exact"}])
            saved.write_text(json.dumps(complete))
            clean = subprocess.run(command, capture_output=True, text=True, timeout=20)
            self.assertEqual(clean.returncode, 0, clean.stderr)
            saved.write_text(json.dumps(dict(complete, outcome="findings", diagnostics=[finding()])))
            reference.write_text("".join(json.dumps(record) + "\n" for record in
                                         (diagnostic(), diagnostic(), dict(reason="build-finished", success=True))))
            repeated = subprocess.run(command, capture_output=True, text=True, timeout=20)
            self.assertEqual(repeated.returncode, 1)
            self.assertEqual(json.loads(repeated.stdout)["distinct"]["counts"]["missing"], 0)
            saved.write_text("private company text")
            invalid = subprocess.run(command, capture_output=True, text=True, timeout=20)
            self.assertEqual(invalid.returncode, 2)
            self.assertNotIn(directory, invalid.stderr)
            self.assertNotIn("private", invalid.stderr)
