"""Stable artifact and report checks for benchmark.py."""
import importlib.util
import json
from pathlib import Path
import unittest

SCRIPT = Path(__file__).with_name("benchmark.py")
SPEC = importlib.util.spec_from_file_location("benchmark", SCRIPT)
benchmark = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(benchmark)


class BenchmarkTests(unittest.TestCase):
    def test_normalizes_json_and_counts_rules(self):
        first = b'{"diagnostics":[{"code":"clippy::unwrap_used","message":"x"}],"gaps":["partial"]}\n'
        second = b'{ "gaps": ["partial"], "diagnostics": [{"message":"x","code":"clippy::unwrap_used"}] }\n'
        self.assertEqual(benchmark.canonical_json(first), benchmark.canonical_json(second))
        self.assertEqual(benchmark.rule_counts(first), {"clippy::unwrap_used": 1})

    def test_time_parser_uses_explicit_units(self):
        parsed = benchmark.parse_time_output("1.20user 0.30system 0:02.01elapsed\n12345maximum resident set size\n")
        self.assertEqual(parsed["wall_seconds"], 2.01)
        self.assertEqual(parsed["cpu_user_seconds"], 1.2)
        self.assertEqual(parsed["cpu_system_seconds"], 0.3)
        self.assertEqual(parsed["max_rss_bytes"], 12345)

    def test_verbose_gnu_time(self):
        output = """User time (seconds): 1.20
System time (seconds): 0.30
Elapsed (wall clock) time (h:mm:ss or m:ss): 0:02.01
Maximum resident set size (kbytes): 12345
"""
        self.assertEqual(benchmark.parse_time_output(output), {
            "cpu_user_seconds": 1.2, "cpu_system_seconds": 0.3,
            "wall_seconds": 2.01, "max_rss_bytes": 12345 * 1024,
        })

    def test_scan_failure_is_fatal_even_with_valid_json(self):
        with self.assertRaises(RuntimeError):
            benchmark.scan_record("whippy", "cold", 2, b'{"diagnostics":[]}',
                                  "1 real 1 user 1 sys\n2 maximum resident set size", 0)

    def test_bsd_time_format_has_explicit_units(self):
        parsed = benchmark.parse_time_output("0.10 real 0.04 user 0.01 sys\n8192 maximum resident set size\n")
        self.assertEqual(parsed["wall_seconds"], 0.1)
        self.assertEqual(parsed["cpu_user_seconds"], 0.04)
        self.assertEqual(parsed["cpu_system_seconds"], 0.01)
        self.assertEqual(parsed["max_rss_bytes"], 8192)

    def test_provider_fixture_exposes_positive_then_quiet_control(self):
        self.assertIn("Option<u8>", benchmark.OPTION_PROVIDER)
        self.assertIn("unwrap()", benchmark.SELF_SOURCE)
        self.assertIn("Custom", benchmark.CUSTOM_PROVIDER)
        self.assertIn("unwrap(self)", benchmark.CUSTOM_PROVIDER)

    def test_scan_artifacts_keep_counts_gaps_and_cache_bytes(self):
        report = {"diagnostics": [{"code": "clippy::unwrap_used"}], "configuration_gaps": ["partial"]}
        result = benchmark.scan_record("synthetic", "cold", 1, json.dumps(report).encode(), "1user 0system 0:01.00elapsed\n2maximum resident set size\n", 17)
        self.assertEqual(result["diagnostic_counts"], {"clippy::unwrap_used": 1})
        self.assertEqual(result["gaps"], ["partial"])
        self.assertEqual(result["cache_bytes"], 17)
        for key in ("wall_seconds", "cpu_user_seconds", "cpu_system_seconds", "max_rss_bytes"):
            self.assertIn(key, result)


if __name__ == "__main__":
    unittest.main()
