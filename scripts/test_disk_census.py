import unittest

from edit_workspace import require_disk_census


class DiskCensus(unittest.TestCase):
    def test_independent_graphs(self):
        require_disk_census({"normal": [9, 16, 9], "test": [9, 9, 9, 16]})

    def test_wrong_distribution(self):
        for normal, test in (
            ([16, 9, 9, 9], [16, 9, 9]),
            ([16, 9, 9], [15, 10, 9, 9]),
            ([16, 9, 9], [16, 9, 9]),
        ):
            with self.subTest(normal=normal, test=test), self.assertRaises(ValueError):
                require_disk_census({"normal": normal, "test": test})
