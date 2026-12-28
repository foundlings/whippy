import json
import unittest

from benchmark import canonical_json
from edit_observations import (METRIC, LINT, batches, checked_report, distribution,
                               require_questions, same_report, usage)


def metric(mode, access="hit", questions=6, reused=6):
    return METRIC + json.dumps(dict(mode=mode, access=access, questions=questions, reused=reused,
                                    packages=2, queries=3)) + "\n"


def report():
    return dict(outcome="findings", evidence={"independent/src/lib.rs": [{"answer": "call"}]},
                coverage=[{"name": LINT, "status": "partial"}], configuration_gaps=["incomplete"],
                diagnostics=[dict(code=LINT, path="independent/src/lib.rs", severity="error",
                                  line=2, column=36, mode="normal"),
                             dict(code="clippy::expect_used", path="independent/src/checks.rs",
                                  severity="error", line=2, column=37, mode="test")])


class EditObservations(unittest.TestCase):
    def test_requested_question_kinds_are_pinned_per_file(self):
        def facts(*names):
            return [{"ask": {"want": name}} for name in names]

        expected = {"one.rs": ("exported_function", "result_return"),
                    "two.rs": ("type", "definition")}
        correct = {path: facts(*names) for path, names in expected.items()}
        require_questions(correct, expected)
        for bad in ({"one.rs": correct["one.rs"]},
                    {**correct, "extra.rs": facts("type")},
                    {**correct, "one.rs": facts("type", "result_return")},
                    {**correct, "two.rs": facts("type", "type")},
                    {**correct, "two.rs": facts("type", "definition", "definition")}):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                require_questions(bad, expected)

    def test_batches_require_complete_consistent_modes(self):
        pair = metric("normal") + metric("test", "miss", reused=0)
        self.assertEqual(batches("other output\n" + pair)["test"]["reused"], 0)
        for invalid in ["", metric("normal"), pair * 2, metric("normal") + metric("unknown"),
                        metric("normal") + metric("test", "other"),
                        metric("normal") + metric("test", questions=1, reused=1),
                        metric("normal") + metric("test", reused=False),
                        metric("normal") + metric("test", "disabled", reused=1)]:
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                batches(invalid)

    def test_partial_hits_require_both_reuse_and_new_work(self):
        test = metric("test")
        normal = metric("normal", "partial", reused=2)
        self.assertEqual(batches(normal + test)["normal"]["reused"], 2)
        for count in [0, 6, 7]:
            with self.assertRaises(ValueError):
                batches(metric("normal", "partial", reused=count) + test)
        with self.assertRaises(ValueError):
            batches(normal.replace('"queries": 3', '"queries": 1').replace(
                '"packages": 2', '"packages": 1') + test)

    def test_rejects_invalid_or_missing_samples(self):
        self.assertEqual(distribution([3, 1, 2]), {"p50": 2, "p95": 3, "p99": 3, "samples": 3})
        self.assertEqual(distribution(list(range(1, 101)))["p99"], 99)
        for invalid in ([], [True], [-1], [float("nan")], [float("inf")]):
            with self.assertRaises(ValueError):
                distribution(invalid)
        with self.assertRaises(ValueError):
            usage("1 real 1 user 1 sys")
        self.assertEqual(usage("1 real 1 user 1 sys\n23 maximum resident set size")["max_rss_bytes"], 23)

    def test_full_comparison_rejects_stale_evidence_sites_levels_and_gaps(self):
        raw = json.dumps(report())
        good = checked_report(raw, status=1, consumers=2, custom=True)
        same_report(good, canonical_json(json.dumps(report(), sort_keys=True)), "same")
        for change in [lambda r: r["diagnostics"][0].update(line=3),
                       lambda r: r["diagnostics"][0].update(column=3),
                       lambda r: r["diagnostics"][0].update(severity="warning"),
                       lambda r: r["diagnostics"].append(r["diagnostics"][0]),
                       lambda r: r["evidence"].clear(),
                       lambda r: r["coverage"].clear(),
                       lambda r: r["configuration_gaps"].clear()]:
            stale = report()
            change(stale)
            with self.assertRaises(ValueError):
                same_report(good, canonical_json(json.dumps(stale)), "changed")
        for status in (0, 2, 3):
            with self.assertRaises(ValueError):
                checked_report(raw, status=status, consumers=2, custom=True)
        with self.assertRaises(ValueError):
            checked_report(raw, status=1, consumers=2, custom=False)
