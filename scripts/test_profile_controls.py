"""Check numeric profile request identity separately from the worker process."""
from copy import deepcopy
import unittest

from profile_controls import verify_numeric_requests


def requests():
    graph = {"members": ["profile_probe"]}
    native = [{"unit": {"mode": mode, "cfg": [index]}, "path": "src/main.rs",
               "asks": [{"span": {"start": start, "end": end}, "want": "numeric_fallback"}
                        for start, end in [(59, 89), (94, 115), (120, 150), (184, 202),
                                           (233, 317), (322, 355), (360, 392), (397, 428), (559, 638)]]}
              for index, mode in enumerate(("normal", "test"))]
    clippy = deepcopy(native)
    for query in clippy:
        for ask in query["asks"]:
            ask["want"] = "clippy_closure_outputs"
    return [(graph, native), (graph, clippy), (graph, deepcopy(native))]


class NumericRequests(unittest.TestCase):
    def test_accepts_both_modes(self):
        verify_numeric_requests(requests())

    def test_rejects_protocol_drift(self):
        for case in ("mode", "cfg", "duplicate", "missing", "span", "kind", "graph", "nagz"):
            with self.subTest(case=case):
                rows = requests()
                normal, test = rows[1][1]
                if case == "mode":
                    test["unit"]["mode"] = "normal"
                elif case == "cfg":
                    test["unit"]["cfg"] = normal["unit"]["cfg"]
                elif case == "duplicate":
                    rows[1][1].append(test)
                elif case == "missing":
                    rows[1][1].pop()
                elif case == "span":
                    for _, queries in rows:
                        queries[1]["asks"][0]["span"]["start"] += 1
                elif case == "kind":
                    normal["asks"][0]["want"] = "numeric_fallback"
                elif case == "graph":
                    rows[1] = ({}, rows[1][1])
                else:
                    rows[2][1][0]["path"] = "src/other.rs"
                with self.assertRaises(ValueError):
                    verify_numeric_requests(rows)
