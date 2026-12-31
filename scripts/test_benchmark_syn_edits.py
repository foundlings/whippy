"""Red controls for the pinned Syn edit benchmark helpers."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock

SCRIPT = Path(__file__).with_name("benchmark-syn-edits.py")
SPEC = importlib.util.spec_from_file_location("benchmark_syn_edits", SCRIPT)
benchmark = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(benchmark)

HEADER = "fn tokens_to_parse_buffer(tokens: &TokenBuffer) -> ParseBuffer {"
SOURCE = ("before\n" + HEADER + "\n" + benchmark.ORIGINAL_BODY + "}\nafter\n").encode()


class StagingTests(unittest.TestCase):
    def test_default_stages_outside_whippy(self):
        root = SCRIPT.resolve().parents[1]
        self.assertFalse(benchmark.staging_parent(None).is_relative_to(root))

    def test_rejects_nested_cargo_workspace(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            (root / "Cargo.toml").write_text("[workspace]\n")
            with self.assertRaisesRegex(ValueError, "Cargo.toml"):
                benchmark.staging_parent(root / "scratch" / "samples")

    def test_accepts_explicit_external_directory(self):
        with tempfile.TemporaryDirectory() as temp:
            parent = Path(temp).resolve() / "samples"
            self.assertEqual(benchmark.staging_parent(parent), parent)


class PrivateBodyEditTests(unittest.TestCase):
    def test_changes_only_the_pinned_private_body_and_can_be_reversed(self):
        edited = benchmark.edit_private_body_bytes(SOURCE)
        self.assertEqual(edited, SOURCE.replace(b"Span::call_site()", b"Span::mixed_site()"))
        self.assertNotEqual(edited, SOURCE)
        self.assertEqual(edited.replace(benchmark.EDITED_BODY.encode(),
                                        benchmark.ORIGINAL_BODY.encode()), SOURCE)
        self.assertIn((HEADER + "\n" + benchmark.EDITED_BODY).encode(), edited)

    def test_rejects_missing_private_function(self):
        with self.assertRaisesRegex(ValueError, "function count"):
            benchmark.edit_private_body_bytes(b"fn other() {}\n")

    def test_rejects_ambiguous_private_function(self):
        with self.assertRaisesRegex(ValueError, "function count"):
            benchmark.edit_private_body_bytes(SOURCE + SOURCE)

    def test_rejects_unrecognized_body(self):
        changed = SOURCE.replace(benchmark.ORIGINAL_BODY.encode(), b"    Ok(None)\n")
        with self.assertRaisesRegex(ValueError, "body mismatch"):
            benchmark.edit_private_body_bytes(changed)


class ProtocolTests(unittest.TestCase):
    def test_no_change_preserves_file_metadata(self):
        source = Mock()
        source.read_bytes.return_value = SOURCE
        benchmark.stage_input(source, SOURCE)
        source.write_bytes.assert_not_called()
        benchmark.stage_input(source, b"changed")
        source.write_bytes.assert_called_once_with(b"changed")

    def test_rejects_wrong_phase_order(self):
        with self.assertRaisesRegex(ValueError, "phase order"):
            benchmark.check_phases(["seed", "body-edit", "no-change", "reversal"])

    def test_accepts_all_phases_in_order(self):
        benchmark.check_phases(["seed", "no-change", "body-edit", "reversal"])

    def test_rejects_clean_status_for_incomplete_result(self):
        raw = b'{"diagnostics":[],"configuration_gaps":["x"],"outcome":"incomplete"}'
        with self.assertRaisesRegex(ValueError, "Whippy status"):
            benchmark.validate_exit(0, raw)


class DigestAndMetricTests(unittest.TestCase):
    def test_accepts_exact_binary_digest(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "binary"
            path.write_bytes(b"reviewed artifact")
            actual = benchmark.sha256(path)
            self.assertEqual(benchmark.verify_digest(path, actual, "test"), actual)

    def test_rejects_wrong_binary_digest(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "binary"
            path.write_bytes(b"unexpected artifact")
            with self.assertRaisesRegex(ValueError, "sha256 mismatch"):
                benchmark.verify_digest(path, "0" * 64, "test")

    def test_recounts_all_scanner_fields(self):
        row = {"source_visits": 9, "reads": 9, "parse_attempts": 8,
               "fact_extractions": 8, "cache_hits": 1, "traversal_ns": 12,
               "read_hash_ns": 11, "parse_ns": 10, "fact_extraction_ns": 9}
        record = benchmark.scanner_record(
            benchmark.SCANNER_PREFIX + json.dumps(row), Path("workspace"))
        self.assertEqual(tuple(record[field] for field in benchmark.COUNT_FIELDS),
                         (9, 9, 8, 8, 1))

    def test_rejects_missing_scanner_record(self):
        with self.assertRaisesRegex(ValueError, "record count"):
            benchmark.scanner_record("ordinary stderr", Path("workspace"))

    def test_rejects_scanner_path_leak(self):
        row = {"source_visits": 1, "reads": 1, "parse_attempts": 1,
               "fact_extractions": 1, "cache_hits": 0, "traversal_ns": 1,
               "read_hash_ns": 1, "parse_ns": 1, "fact_extraction_ns": 1,
               "workspace": "private/workspace"}
        with self.assertRaisesRegex(ValueError, "workspace path"):
            benchmark.scanner_record(
                benchmark.SCANNER_PREFIX + json.dumps(row), Path("private/workspace"))


if __name__ == "__main__":
    unittest.main()
