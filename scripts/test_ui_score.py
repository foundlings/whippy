from collections import Counter
import unittest

from oracle import Site, require_ui_score


class UiScore(unittest.TestCase):
    def test_multiplicity_and_floor(self):
        site = Site("clippy::wildcard_enum_match_arm", "ui/example.rs", 1, 2)
        pinned = Counter({site: 182})
        require_ui_score(pinned, Counter({site: 181}))
        with self.assertRaisesRegex(ValueError, "extra"):
            require_ui_score(pinned, Counter({site: 183}))
        with self.assertRaisesRegex(ValueError, "matched"):
            require_ui_score(pinned, Counter({site: 180}))
