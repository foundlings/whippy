"""Keep method, literal and return-type questions distinct in cache replays."""
import copy
import unittest

from mode_requests import check_reply


def example(extended, mode="normal"):
    end, name = {"normal": (83, "unwrap"), "test": (89, "expect")}[mode]
    fields = [
        (64, 66, "builtin_type_path", {"listed": None}),
        (69, 74, "type", {"type": {"adt": {"origin": "builtin", "path": "option::Option",
                                       "arguments": [{"integer": "u8"}]}}}),
        (69, end, "definition", {"definition": {"method": {
            "owner": {"kind": "inherent", "origin": "builtin", "path": "option::Option"},
            "name": name}}}),
        (69, end, "literal_extraction", {"holds": False}),
    ]
    if extended:
        fields.append((69, end, "type", {"type": {"integer": "u8"}}))
    facts = [{"ask": {"span": {"start": start, "end": stop}, "want": want},
              "provenance": "source", "answer": answer} for start, stop, want, answer in fields]
    return ({"unit": {"mode": mode}, "asks": [copy.deepcopy(f["ask"]) for f in facts]},
            {"status": "facts", "facts": facts})


class ModeReplies(unittest.TestCase):
    def test_receiver_and_return_types_are_separate(self):
        for mode in ["normal", "test"]:
            for extended in [False, True]:
                check_reply("valid", *example(extended, mode), extended=extended)

    def test_reject_modified_facts_even_when_query_and_reply_agree_on_order(self):
        def duplicate(query, facts):
            query["asks"].append(query["asks"][-1])
            facts.append(facts[-1])

        def reorder(query, facts):
            query["asks"].reverse()
            facts.reverse()

        def missing(query, facts):
            del query["asks"][3]
            del facts[3]

        for mutate in [duplicate, reorder, missing]:
            query, reply = example(True)
            mutate(query, reply["facts"])
            with self.subTest(mutate=mutate.__name__), self.assertRaises(ValueError):
                check_reply("mutated", query, reply, extended=True)

    def test_reject_wrong_span_provenance_method_value_or_missing_return(self):
        for index, replacement in enumerate([
                {"answer": {"listed": "u8"}},
                {"answer": {"type": {"integer": "u8"}}},
                {"answer": {"definition": {"method": {"name": "expect"}}}},
                {"answer": {"holds": True}},
                {"answer": {"type": {"integer": "u16"}}}]):
            query, reply = example(True)
            reply["facts"][index].update(replacement)
            with self.subTest(index=index), self.assertRaises(ValueError):
                check_reply("wrong answer", query, reply, extended=True)
        query, reply = example(False, "test")
        with self.assertRaises(ValueError):
            check_reply("missing return", query, reply, extended=True)
        for replacement in [{"provenance": "expansion"}, {"ask": query["asks"][0]}]:
            wrong = copy.deepcopy(reply)
            wrong["facts"][2].update(replacement)
            with self.assertRaises(ValueError):
                check_reply("misplaced", query, wrong, extended=False)
        query["asks"][2]["span"]["end"] = 83
        reply["facts"][2]["ask"]["span"]["end"] = 83
        with self.assertRaises(ValueError):
            check_reply("wrong mode span", query, reply, extended=False)
