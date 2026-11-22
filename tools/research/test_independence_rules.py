"""Pair-label checks. They do not treat a documentation file as broker evidence."""

from __future__ import annotations

import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import independence_rules as rules

ROOT = Path(__file__).resolve().parents[2]
PLAN = ROOT / "contracts" / "verification-plans"
FROZEN_ADJUDICATION_SHA256 = (
    "802d5a38b7ab3d1689d006014221bd0f260550e5e91df8313b43b16a9f210fe7"
)


def _load(name: str) -> dict:
    path = PLAN / name
    raw = path.read_bytes()
    if raw.startswith(b"\xef\xbb\xbf") or b"\r" in raw:
        raise AssertionError(f"line ending or BOM in {name}")
    return json.loads(raw.decode("utf-8"))


class RuleTests(unittest.TestCase):
    def test_forbidden_classes_cannot_verify(self) -> None:
        for candidate_class in sorted(rules.FORBIDDEN_CLASSES):
            defects = rules.verified_pair_defects(
                {
                    "pair_status": "VERIFIED_PAIR",
                    "candidate_class": candidate_class,
                    "candidate_sha256": "ab" * 32,
                    "candidate_documentation_bytes_retrieved": True,
                    "version_equivalence": "PASS",
                    "version_mapping": "commit example",
                    "official_authenticity": "PASS",
                    "independence_assessment": "PASS",
                    "wording_unambiguous": True,
                    "comparison_result": "NORMALIZED_BYTE_EQUAL",
                    "primary_url": "https://www.interactivebrokers.com/docs/example",
                    "candidate_url": "https://github.com/ibkr-campus/API-documentation/blob/main/example?plain=1",
                }
            )
            self.assertIn("forbidden_class", defects, candidate_class)

    def test_same_url_missing_bytes_and_missing_version_cannot_verify(self) -> None:
        same = rules.verified_pair_defects(
            {
                "pair_status": "VERIFIED_PAIR",
                "primary_url": "https://www.interactivebrokers.com/docs/same",
                "candidate_url": "https://www.interactivebrokers.com/docs/same",
                "candidate_sha256": None,
                "candidate_documentation_bytes_retrieved": False,
                "version_equivalence": "UNKNOWN",
                "version_mapping": "UNRECORDED",
                "official_authenticity": "UNKNOWN",
                "independence_assessment": "UNKNOWN",
                "wording_unambiguous": False,
                "comparison_result": "NOT_RUN_NO_CANDIDATE_BODY",
            }
        )
        for defect in (
            "same_url_repeat",
            "missing_candidate_sha256",
            "missing_second_archive",
            "missing_version_equivalence",
            "missing_version_mapping",
            "authenticity_not_pass",
            "independence_not_pass",
            "wording_not_unambiguous",
            "comparison_not_equal",
        ):
            self.assertIn(defect, same)

    def test_pending_row_is_not_rewritten_into_a_pass(self) -> None:
        self.assertEqual(
            rules.verified_pair_defects(
                {"pair_status": "SECOND_COPY_PENDING", "candidate_sha256": None}
            ),
            [],
        )
        self.assertEqual(
            rules.verified_pair_defects(
                {
                    "pair_status": "INDEPENDENCE_ADJUDICATION_PENDING",
                    "candidate_sha256": "cd" * 32,
                }
            ),
            [],
        )

    def test_committed_pair_file_has_exactly_29_pending_rows(self) -> None:
        document = _load("TRD-ARCH-03B5.3-pair-evaluation.json")
        self.assertEqual(document["document_role"], "NON_RUNTIME_NON_WIRE_PAIR_EVALUATION")
        self.assertEqual(document["pair_count"], 29)
        self.assertEqual(document["verified_pair_count"], 0)
        self.assertEqual(document["arch_dec_49_satisfied"], False)
        self.assertEqual(document["external_broker_tests_executed"], False)
        self.assertEqual(document["reads_approved"], "NO_READS_APPROVED")
        self.assertEqual(document["live_trading_authorized"], False)
        self.assertEqual(document["arch_dec_63_assigned"], False)
        self.assertEqual(
            document["independence_policy"], "INDEPENDENCE_ADJUDICATION_PENDING"
        )
        rows = document["pairs"]
        self.assertEqual(len(rows), 29)
        ids = [row["primary_source_id"] for row in rows]
        self.assertEqual(len(ids), len(set(ids)))
        self.assertEqual(ids, [f"SRC-03B51-{number:03d}" for number in range(1, 30)])
        for row in rows:
            self.assertEqual(row["pair_status"], "SECOND_COPY_PENDING")
            self.assertEqual(row["primary_version"], "UNRECORDED")
            self.assertIsNone(row["candidate_sha256"])
            self.assertEqual(row["candidate_documentation_bytes_retrieved"], False)
            self.assertNotEqual(row["version_equivalence"], "PASS")
            self.assertEqual(rules.verified_pair_defects(row), [])
            self.assertNotEqual(row["pair_status"], "VERIFIED_PAIR")
        order = next(row for row in rows if row["primary_source_id"] == "SRC-03B51-008")
        classes = {item["class"] for item in order["rejected_candidates"]}
        self.assertIn("SAME_URL_REPEAT", classes)
        self.assertIn("SAME_ORIGIN_ALTERNATE_FORMAT", classes)
        self.assertTrue(
            all(item["acceptable_independent_copy"] is False for item in order["rejected_candidates"])
        )
        for case in document["negative_cases"]:
            self.assertNotEqual(case["pair_status"], "VERIFIED_PAIR")
            self.assertEqual(case["acceptable_independent_copy"], False)

    def test_retrieval_log_stays_inside_the_three_urls(self) -> None:
        document = _load("TRD-ARCH-03B5.3-retrieval-and-provenance.json")
        self.assertEqual(document["external_broker_tests_executed"], False)
        self.assertEqual(document["source_bytes_obtained"], False)
        self.assertEqual(document["fetch_blocker"], "FETCH_BLOCKED_SCOPE")
        self.assertEqual(document["redirects_followed"], 0)
        allowed = {
            "https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/landing-page/index.mdx?plain=1",
            "https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/tws-api/pages/doc/api-introduction.mdx?plain=1",
            "https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/web-api/pages/introduction/introduction.mdx?plain=1",
        }
        self.assertGreaterEqual(len(document["requests"]), 1)
        for request in document["requests"]:
            self.assertIn(request["requested_url"], allowed)
            self.assertEqual(request["cookies_sent"], False)
            self.assertEqual(request["redirects_followed"], 0)
            self.assertNotIn("raw.githubusercontent.com", request["requested_url"])
            self.assertNotIn("api.github.com", request["requested_url"])
        for host in document["hosts_not_requested"]:
            self.assertNotEqual(host, "github.com")
        self.assertIn("raw.githubusercontent.com", document["hosts_not_requested"])
        self.assertIn("api.github.com", document["hosts_not_requested"])
        self.assertIn("codeload.github.com", document["hosts_not_requested"])

    def test_adjudication_file_was_not_rewritten_after_the_freeze(self) -> None:
        path = PLAN / "TRD-ARCH-03B5.3-independence-adjudication.md"
        import hashlib

        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        self.assertEqual(digest, FROZEN_ADJUDICATION_SHA256)


if __name__ == "__main__":
    unittest.main()
