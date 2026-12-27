import unittest
import inference
from oracle import Site


class Inference(unittest.TestCase):
    def test_offsets_use_scalar_columns(self):
        raw = "å\nλX".encode()
        self.assertEqual(inference.location(raw, 5), (2, 2))
        with self.assertRaises(ValueError):
            inference.location(raw, len(raw))

    def test_no_repeated_site_within_candidate(self):
        a = Site("clippy::arithmetic_side_effects", "src/lib.rs", 2, 2)
        b = Site("unused_imports", "src/lib.rs", 3, 4)
        logs = [("one", [a, a, b]), ("two", [a])]
        self.assertEqual(inference.sites(logs), {a})


if __name__ == "__main__":
    unittest.main()
