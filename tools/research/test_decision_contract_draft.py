"""Offline checks for the TRD-ARCH-03B.6.1 draft contracts.

These tests read local files. They do not open a socket, and they do not
promote historical evidence. A pass is not ratification.
"""

from __future__ import annotations

import hashlib
import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PLAN = ROOT / "contracts" / "verification-plans"

PROTECTED = {
    "contracts/registry/registry.json": (
        "7abed2af5363726403175c6524bd7a4d05d36b8735ad48442fc26941f8d98197",
        44332,
    ),
    "contracts/source-manifest.json": (
        "82b205d27172ad234d46cfa2a59f0f4785128dd7a6282dea1aab32b412fc2808",
        17945,
    ),
    "contracts/sources/ADFR-Consolidated-v1.0.json": (
        "272a6dabdb411701a25dd708577dbb498c7a7cd2754d83c612e85454a178a1d5",
        29880,
    ),
    "contracts/sources/ADFR-Consolidated-v1.0.csv": (
        "b5577302650e3d497465b93063d149313ec1197a38ddad3a9e7a6f223757ec32",
        13138,
    ),
    "contracts/decisions/ARCH-DEC-49-bis-62-2026-11-15.md": (
        "5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648",
        51486,
    ),
}


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


class DecisionContractDraftTest(unittest.TestCase):
    def test_protected_hashes_and_counts(self) -> None:
        for relative, (expected_hash, expected_len) in PROTECTED.items():
            path = ROOT / relative
            data = path.read_bytes()
            self.assertEqual(len(data), expected_len, relative)
            self.assertEqual(sha256(path), expected_hash, relative)
            self.assertNotIn(b"\r\n", data, relative)

        matrix = json.loads(
            (PLAN / "TRD-ARCH-03B6.1-claim-requirement-matrix.json").read_text(
                encoding="utf-8"
            )
        )
        trace = json.loads(
            (PLAN / "TRD-ARCH-03B6.1-conflict-traceability.json").read_text(
                encoding="utf-8"
            )
        )
        self.assertEqual(matrix["document_role"], "NON_RUNTIME_NON_WIRE_DRAFT_CLASSIFICATION")
        self.assertEqual(matrix["status"], "DRAFT_NOT_RATIFIED")
        self.assertFalse(matrix["policy_in_force"])
        self.assertFalse(matrix["supersession_decided"])
        self.assertFalse(matrix["arch_dec_49_satisfied"])
        self.assertFalse(matrix["proposed_ids_63_through_74_allocated"])
        self.assertEqual(matrix["claim_count"], 27)
        self.assertEqual(matrix["e0_inventory_requirement_count"], 14)
        self.assertEqual(matrix["predecessor_count_check"]["documented_claims"], 13)
        self.assertEqual(
            matrix["predecessor_count_check"]["claims_with_obtained_documentation_links"],
            23,
        )
        self.assertEqual(len(trace["primaries"]), 29)
        self.assertEqual(len(trace["pairs"]), 29)
        self.assertEqual(len(trace["claims"]), 27)
        self.assertEqual(len(trace["scenarios"]), 43)
        self.assertEqual(len(trace["adfr"]["entries"]), 78)
        self.assertEqual(len(trace["manifest_sources"]), 12)
        self.assertEqual(trace["verified_pair_count"], 0)
        self.assertFalse(trace["arch_dec_60_superseded"])
        self.assertFalse(trace["live_trading_authorized"])
        self.assertEqual(trace["reads_approved"], "NO_READS_APPROVED")
        self.assertTrue(
            all(row["pair_status"] == "SECOND_COPY_PENDING" for row in trace["primaries"])
        )
        self.assertTrue(
            all(row["execution"] == "NOT_EXECUTED" for row in trace["claims"])
        )
        self.assertTrue(
            all(row["execution"] == "NOT_EXECUTED" for row in trace["scenarios"])
        )
        self.assertTrue(
            all(row["verification"] == "NOT_VERIFIED" for row in trace["adfr"]["entries"])
        )
        self.assertTrue(
            all(row["current_e0_suitability"] == "NOT_SUITABLE" for row in matrix["claims"])
        )

    def test_contracts_stay_draft(self) -> None:
        contracts = (PLAN / "TRD-ARCH-03B6.1-decision-contracts.md").read_text(
            encoding="utf-8"
        )
        supersession = (PLAN / "TRD-ARCH-03B6.1-supersession-draft.md").read_text(
            encoding="utf-8"
        )
        self.assertIn("DRAFT_NOT_RATIFIED", contracts)
        self.assertIn("Not allocated", contracts)
        self.assertIn("ARCH-DEC-60 is not superseded", supersession)
        self.assertNotIn("hereby ratified", contracts)
        self.assertNotIn("hereby ratified", supersession)


if __name__ == "__main__":
    unittest.main()
