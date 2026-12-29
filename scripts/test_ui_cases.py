import unittest
from pathlib import Path
from ui_cases import read_cases
from oracle import Site, read_ui_baseline
from scan_ui import references as ordinary_references
from ui_coverage_routes import load_routes


class Fixtures(unittest.TestCase):
    def test_all_registry_clippy_names_have_verification_routes(self):
        sites = read_cases()
        self.assertIn(Site("clippy::unwrap_used", "ui/unwrap_expect_used.rs", 26, 5), sites)
        self.assertIn(Site("clippy::expect_used", "ui/unwrap_expect_used.rs", 29, 5), sites)
        self.assertIn(Site("clippy::mod_module_files",
                           "ui-cargo/module_style/fail_no_mod/src/bad/mod.rs", 1, 1), sites)
        names = {row.split("`")[1] for row in Path("docs/lint-status.md").read_text().splitlines()
                 if row.startswith("| `clippy::")}
        self.assertIn("clippy::indexing_slicing", names)
        routes = load_routes(names, sites, ordinary_references())
        self.assertEqual(names, routes.selected | routes.ordinary | routes.independent.keys())
        self.assertLessEqual({site.lint for site in read_ui_baseline()}, routes.selected)

    def test_capture_priority_controls_exist_before_enabling_rules(self):
        names = {site.lint for site in read_cases()}
        for name in ["clippy::clone_on_copy", "clippy::useless_conversion"]:
            with self.subTest(name=name):
                self.assertIn(name, names)


if __name__ == "__main__":
    unittest.main()
