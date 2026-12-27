from collections import Counter
import unittest
from unittest.mock import patch

from oracle import Site, require_ui_score


class UiScore(unittest.TestCase):
    def setUp(self):
        self.duplicate = Site("clippy::indexing_slicing", "ui/indexing.rs", 2, 5)
        self.shifted = Site("clippy::indexing_slicing", "ui/indexing.rs", 2, 6)
        self.other = Site("clippy::needless_borrow", "ui/borrow.rs", 3, 5)
        self.improvement = Site("clippy::needless_borrow", "ui/borrow.rs", 4, 5)
        floor = Site("clippy::wildcard_enum_match_arm", "ui/example.rs", 1, 2)
        self.retained = Counter({floor: 181, self.duplicate: 2, self.other: 1})
        self.pinned = self.retained + Counter({self.shifted: 1, self.improvement: 1})

    def check_score(self, pinned, actual, retained):
        with patch("oracle.read_ui_baseline", return_value=retained, create=True):
            require_ui_score(pinned, actual)

    def test_exact_and_strict_superset_match(self):
        self.check_score(self.pinned, self.retained, self.retained)
        self.check_score(self.pinned, self.retained + Counter({self.improvement: 1}), self.retained)

    def test_lost_duplicate_fails(self):
        observed = self.retained - Counter({self.duplicate: 1})
        with self.assertRaisesRegex(ValueError, "lost previously matched"):
            self.check_score(self.pinned, observed, self.retained)

    def test_shifted_primary_fails_even_at_another_pinned_site(self):
        observed = self.retained - Counter({self.duplicate: 1}) + Counter({self.shifted: 1})
        with self.assertRaisesRegex(ValueError, "lost previously matched"):
            self.check_score(self.pinned, observed, self.retained)

    def test_exchanging_equal_totals_fails(self):
        observed = self.retained - Counter({self.other: 1}) + Counter({self.improvement: 1})
        self.assertEqual(observed.total(), self.retained.total())
        with self.assertRaisesRegex(ValueError, "lost previously matched"):
            self.check_score(self.pinned, observed, self.retained)

    def test_missing_pinned_reference_fails(self):
        pinned = self.pinned - Counter({self.duplicate: 1})
        with self.assertRaisesRegex(ValueError, "baseline sites missing from pinned"):
            self.check_score(pinned, pinned, self.retained)

    def test_empty_baseline_fails(self):
        with self.assertRaisesRegex(ValueError, "empty UI baseline"):
            self.check_score(self.pinned, self.retained, Counter())

    def test_multiplicity_and_floor(self):
        site = Site("clippy::wildcard_enum_match_arm", "ui/example.rs", 1, 2)
        pinned = Counter({site: 182})
        retained = Counter({site: 181})
        self.check_score(pinned, retained, retained)
        with self.assertRaisesRegex(ValueError, "extra"):
            self.check_score(pinned, Counter({site: 183}), retained)
        with self.assertRaisesRegex(ValueError, "matched"):
            self.check_score(pinned, Counter({site: 180}), retained)
