from collections import Counter
from pathlib import Path
import os
import tempfile
import tomllib
import unittest
from unittest.mock import patch

import scan_ui

from oracle import Site
from ui_scan import ASYNC_IO_LOCK, attempt, compare, isolate_auxiliary, prepare

NAME = "clippy::unwrap_used"
PATH = "ui/example.rs"
SITE = Site(NAME, PATH, 1, 24)
MISSING = Site("clippy::missing", PATH, 2, 4)


def finding(column=24, severity="error", code=NAME):
    return dict(code=code, path=PATH, line=1, column=column, severity=severity)


def report(*diagnostics):
    return dict(coverage=[{"name": NAME}], outcome="findings" if diagnostics else "incomplete",
                diagnostics=diagnostics, configuration_gaps=[{"kind": "unanswered"}],
                scope={"units": 1, "parsed_visits": 1})


class BroadScan(unittest.TestCase):
    def test_replay_prevents_dependency_seeding_and_rejects_old_products(self):
        with (tempfile.TemporaryDirectory() as temp,
              patch.dict(os.environ, KACHE_SEED_NEW_TARGETS="1"),
              patch.object(scan_ui, "prepare", return_value=Counter()),
              patch.object(scan_ui.subprocess, "Popen") as spawn):
            def observed(*, timeout):
                env = spawn.call_args.kwargs["env"]
                self.assertEqual(env["KACHE_SEED_NEW_TARGETS"], "0")
                product = Path(env["CARGO_TARGET_DIR"]) / "cached.rlib"
                product.touch()
                os.utime(product, (1, 1))
                return 0

            spawn.return_value.wait.side_effect = observed
            with self.assertRaisesRegex(ValueError, "unexpected build products"):
                list(scan_ui.scan([PATH], Path(temp), "whippy"))
            self.assertEqual(os.environ["KACHE_SEED_NEW_TARGETS"], "1")

    def test_harness_directive_and_written_test_attributes(self):
        with tempfile.TemporaryDirectory() as temp:
            source, root = Path(temp) / "source", Path(temp) / "scan"
            (source / "ui").mkdir(parents=True)
            root.mkdir()
            examples = {
                "ui/plain.rs": '// #[test]\nfn main() { let _ = "#[test]"; }',
                "ui/manual.rs": "//@ compile-flags: --test -D warnings\nfn helper() {}",
                "ui/nested.rs": "mod tests {\n    #[test]\n    fn example() {}\n}",
                "ui/flag.rs": "//@compile-flags: --test-threads=2\nfn main() {}",
            }
            for name, text in examples.items():
                (source / name).write_text(text)
            prepare(source, root, examples)
            data = tomllib.loads((root / "Cargo.toml").read_text())
            self.assertEqual({row["path"] for row in data["test"]}, {"ui/manual.rs", "ui/nested.rs"})
            self.assertEqual({row["path"] for row in data["bin"]}, {"ui/plain.rs", "ui/flag.rs"})

    def test_known_auxiliary_supplies_only_the_importer(self):
        for crate, filename in (("interior_mutable_const", "interior_mutable_const.rs"),
                                ("non_exhaustive_struct", "non-exhaustive-struct.rs")):
            with self.subTest(crate=crate):
                self.check_helper(crate, filename)

    def check_helper(self, crate, filename):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            source = directory / "source"
            (source / "ui/auxiliary").mkdir(parents=True)
            helper = source / "ui/auxiliary" / filename
            payload = b"pub const VALUE: u32 = 7;\n"
            helper.write_bytes(payload)
            inputs = {
                "ui/plain.rs": "fn main() {}",
                "ui/importer.rs": "//@aux-build:" + filename + "\nfn main() {}",
                "ui/other.rs": "//@aux-build:other.rs\nfn main() {}",
            }
            for path, text in inputs.items():
                (source / path).write_text(text)
            self.assertEqual(list(isolate_auxiliary(source, list(inputs))),
                             [["ui/plain.rs"], ["ui/importer.rs"], ["ui/other.rs"]])
            mixed = directory / "mixed"
            mixed.mkdir()
            with self.assertRaises(ValueError):
                prepare(source, mixed, list(inputs))
            for path in inputs:
                root = directory / Path(path).stem
                root.mkdir()
                prepare(source, root, [path])
                manifest = tomllib.loads((root / "Cargo.toml").read_text())
                lock = tomllib.loads((root / "Cargo.lock").read_text())
                if path != "ui/importer.rs":
                    self.assertNotIn("dependencies", manifest)
                    self.assertEqual(len(lock["package"]), 1)
                    continue
                dep = manifest["dependencies"][crate]["path"]
                dep_root = root / dep
                self.assertIn(dep, manifest["workspace"]["exclude"])
                library = tomllib.loads((dep_root / "Cargo.toml").read_text())
                self.assertFalse(library["package"]["build"])
                self.assertEqual((dep_root / library["lib"]["path"]).read_bytes(), payload)
                self.assertEqual([row["path"] for row in manifest["bin"]], [path])
                self.assertEqual({row["name"] for row in lock["package"]},
                                 {crate, "whippy-ui-scan"})

    def test_async_io_fixture_isolated_with_pinned_dependency_lock(self):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            source = directory / "source"
            (source / "ui").mkdir(parents=True)
            (source / "ui/unused_io_amount.rs").write_text("fn main() {}\n")
            regular = "ui/regular.rs"
            (source / regular).write_text("fn main() {}\n")
            (source / "ui/after.rs").write_text("fn main() {}\n")
            self.assertEqual(list(isolate_auxiliary(
                source, [regular, "ui/unused_io_amount.rs", "ui/after.rs"])),
                [[regular], ["ui/unused_io_amount.rs"], ["ui/after.rs"]])

            root = directory / "scan"
            root.mkdir()
            prepare(source, root, ["ui/unused_io_amount.rs"])
            manifest = tomllib.loads((root / "Cargo.toml").read_text())
            self.assertEqual(manifest["dependencies"], {
                "futures": "=0.3.34",
                "tokio": {"version": "=1.55.1", "features": ["io-util"]},
            })
            lock = tomllib.loads((root / "Cargo.lock").read_text())
            self.assertEqual((root / "Cargo.lock").read_bytes(), ASYNC_IO_LOCK.read_bytes())
            packages = {(pkg["name"], pkg["version"]) for pkg in lock["package"]}
            self.assertIn(("futures", "0.3.34"), packages)
            self.assertIn(("tokio", "1.55.1"), packages)
            with self.assertRaises(ValueError):
                prepare(source, root, [regular, "ui/unused_io_amount.rs"])

    def test_multiplicity_levels_columns_and_unregistered_expectations(self):
        run = attempt([PATH], 1, report(finding(), finding(25), finding(severity="warning"),
                                        finding(), finding(), finding(code="dead_code")))
        score = compare([SITE, SITE, SITE, MISSING], [run])
        self.assertEqual(score.matches, Counter({SITE: 3}))
        self.assertEqual(score.missed, Counter({MISSING: 1}))
        self.assertEqual(score.extra, Counter({SITE: 1, Site(NAME, PATH, 1, 25): 1}))
        self.assertEqual(score.other, Counter(dead_code=1))
        self.assertEqual(score.gaps, Counter(unanswered=1))
        self.assertEqual(score.untracked, Counter({MISSING: 1}))
        score = compare([SITE, SITE], [attempt([PATH], 1, report(finding(), finding(severity="warning")))])
        self.assertEqual(score.levels, Counter({SITE: 1}))
        self.assertEqual(score.matches, Counter({SITE: 1}))
        shifted = compare([SITE], [attempt([PATH], 1, report(finding(25)))])
        self.assertEqual(shifted.missed, Counter({SITE: 1}))
        self.assertEqual(shifted.extra.total(), 1)

    def test_failed_or_incomplete_inputs_cannot_certify_a_site(self):
        failed = report()
        failed.update(outcome="failed", diagnostics=[{"code": "worker_exit"}])
        run = attempt([PATH], 2, failed)
        observed = compare([SITE], [run])
        self.assertEqual(observed.failed, Counter({SITE: 1}))
        self.assertFalse(observed.matches or observed.missed)
        self.assertEqual(compare([SITE], [attempt([PATH], 0, report())]).missed.total(), 1)
        with self.assertRaises(ValueError):
            compare([SITE], [])
        with self.assertRaises(ValueError):
            compare([SITE], [run, run])
        for row in (finding(0), finding(severity="unknown"), finding(code="clippy::other")):
            with self.subTest(row=row), self.assertRaises(ValueError):
                attempt([PATH], 1, report(row))
        with self.assertRaises(ValueError):
            attempt([PATH], 0, report(finding()))

    def test_only_verified_inputs_and_explicit_targets(self):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            source = directory / "source"
            (source / "ui").mkdir(parents=True)
            original = b"//@edition:2018\n//@compile-flags: --test\nfn example() {}\n"
            (source / PATH).write_bytes(original)
            root = directory / "scan"
            root.mkdir()
            prepare(source, root, [PATH])
            data = tomllib.loads((root / "Cargo.toml").read_text())
            self.assertFalse(data["package"]["build"])
            self.assertFalse(data["package"]["autobins"])
            self.assertNotIn("dependencies", data)
            self.assertEqual(data["test"][0]["edition"], "2018")
            self.assertEqual(data["test"][0]["path"], PATH)
            self.assertEqual((root / PATH).read_bytes(), original)
            self.assertTrue((root / "Cargo.lock").is_file())
            with self.assertRaises(FileNotFoundError):
                prepare(source, root, ["ui/dropped.rs"])
            with self.assertRaises(ValueError):
                prepare(source, root, ["ui/../build.rs"])

    def test_reconcile_saved_batches_including_failure_and_incomplete_inspection(self):
        from ui_measure import decode_runs, encode, summarize

        run = dict(attempt([PATH], 1, report(finding())), requirements={})
        restored = decode_runs(encode([run]))
        self.assertEqual(restored, [run])
        self.assertIn("| 1 | 0 | 0 | 0 | 0 |", summarize([SITE], restored))
        for patch in (dict(status=0), dict(outcome="complete"), dict(other={"dead_code": -1}),
                      dict(paths=["ui/absent.rs"]), dict(names=[]), dict(sites=[])):
            with self.subTest(patch=patch), self.assertRaises(ValueError):
                summarize([SITE], [dict(run, **patch)])
        missing = report(finding())
        missing["scope"]["parsed_visits"] = 0
        with self.assertRaises(ValueError):
            attempt([PATH], 1, missing)

    def test_failed_root_explains_lost_visit_without_losing_other_diagnostics(self):
        good = Site(NAME, "ui/other.rs", 1, 24)
        parse = dict(code="parse", path=PATH)
        diagnostic = dict(finding(), path=good.path)
        r = report(parse, parse, diagnostic, dict(code="read", path="ui/aux/helper.rs"))
        r["scope"]["units"] = 2
        run = attempt([PATH, good.path], 1, r)
        score = compare([SITE, good], [run])
        self.assertEqual(score.failed, Counter({SITE: 1}))
        self.assertEqual(score.matches, Counter({good: 1}))
        self.assertEqual(score.other, Counter(parse=2, read=1))
        self.assertFalse(score.missed or score.extra)
        r["scope"]["parsed_visits"] = 0
        with self.assertRaises(ValueError):
            attempt([PATH, good.path], 1, r)
