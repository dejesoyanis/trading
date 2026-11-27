"""Offline checks for the TRD-ARCH-03B.6.1.1 revised drafts.

The checks read the drafted tables and apply the stated predicates to synthetic
fixtures. A pass is not ratification, not an E0 or E4 result, and not broker evidence.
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
    "contracts/verification-plans/TRD-ARCH-03B4-ibkr-verification-protocol.md": (
        "70eea6d1ab6047c56baed77f5ee42631c7ed4da348a2c4387796334a1335530c",
        8773,
    ),
    "contracts/verification-plans/TRD-ARCH-03B6.1-ratification-review.md": (
        "4a47e414cc1a202649bd84997aab3ed50809be3e2786f97991930eeab83a64e9",
        10365,
    ),
    "contracts/verification-plans/TRD-ARCH-03B6.1-decision-contracts.md": (
        "5594a0d698461bec801140d0e4ab69ab1141ae21dda92b2f68d7ef1adc9af6a7",
        38293,
    ),
    "contracts/verification-plans/TRD-ARCH-03B6.1-purpose-policy-matrix.md": (
        "36eeb02ec69d75b086d43198f071bb3f787cd0c881652e787aa0a056a4324049",
        14230,
    ),
    "contracts/verification-plans/TRD-ARCH-03B6.1-claim-requirement-matrix.json": (
        "a57acf1590c7fdde770240c0943f1c6266cd9ffa440515773427853b9b644d04",
        50075,
    ),
    "contracts/verification-plans/TRD-ARCH-03B6.1-supersession-draft.md": (
        "505a2ffcb9e801c1916a1969136ec0492f7a9299bf6e0d6bbfdcb5f12c683ecc",
        9603,
    ),
    "contracts/verification-plans/TRD-ARCH-03B6.1-conflict-traceability.json": (
        "531c10e49fbb3bd3635fb34a037a7512037b6290ff339a894d38380c03b160ef",
        73398,
    ),
    "docs/architecture/TRD-ARCH-03B.6.1-report.md": (
        "d670e3b43a94d46f9554e3062017ad06dae0bb9035e07ab9023299e7640cf435",
        11541,
    ),
    "research-archive/custody-exports/ibkr-public-docs-primary-v1.ibkr-custody-pack.zip": (
        "c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e",
        736238,
    ),
}

RUBRIC_SHA = "c5801ac7fd7a9775d31c951ee882b63b69415ed7f340e344abf2b98fd71d2e54"
DISPUTED = {
    "IBKR-CLM-01",
    "IBKR-CLM-04",
    "IBKR-CLM-11",
    "T-04",
    "T-05",
    "T-07",
    "T-09",
}


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load_json(name: str) -> dict:
    return json.loads((PLAN / name).read_text(encoding="utf-8"))


def d_state(facts: dict) -> str:
    """Acquisition-path state from FQ-01B. Content corroboration is separate."""
    if not facts.get("has_second"):
        return "NONE"
    if facts.get("relevant_dependency") is True:
        return "DEPENDENT_PATH"
    if facts.get("dependency_known") is False or facts.get("path_known") is False:
        return "UNKNOWN"
    blocked = (
        facts.get("same_url")
        or facts.get("content_negotiation")
        or facts.get("same_origin_alt")
        or facts.get("github_404")
        or facts.get("different_host_only")
    )
    proved = (
        facts.get("distinct_paths_proved")
        and facts.get("relationship_documented")
        and facts.get("separate_review")
        and facts.get("failure_domain")
    )
    if blocked and not proved:
        return "NONE"
    if facts.get("same_author") and not proved:
        return "UNKNOWN"
    if facts.get("common_upstream") and not facts.get("relevant_dependency") and not proved:
        return "UNKNOWN"
    if proved:
        return "INDEPENDENT_PATH"
    return "UNKNOWN"


def draft_suitable(purpose: str, facts: dict) -> tuple[bool, list[str]]:
    """Hypothetical draft evaluator. It never emits authorization."""
    reasons: list[str] = []
    if not facts.get("synthetic"):
        reasons.append("SYNTHETIC_NOT_EXTERNAL")
    if not facts.get("requirement_set"):
        reasons.append("EMPTY_REQUIREMENT_SET")
    if facts.get("applicability") == "UNKNOWN":
        reasons.append("UNKNOWN_APPLICABILITY")
    if not facts.get("class_approved"):
        reasons.append("UNAPPROVED_CLASS")
    if facts.get("dimension") == "UNCLASSIFIED":
        reasons.append("UNCLASSIFIED_REQUIREMENT")
    if purpose != "RESEARCH_REFERENCE":
        if facts.get("conflict") != "CLEAR":
            reasons.append("CONFLICT_NOT_CLEAR")
    else:
        if not facts.get("research_disclosed") or not facts.get("non_ratifying"):
            reasons.append("RESEARCH_NOT_ASSERTION")
        if facts.get("asserts_disputed"):
            reasons.append("RESEARCH_NOT_ASSERTION")
    if purpose == "E0_DOCUMENTARY_READINESS":
        if not facts.get("inventory_frozen"):
            reasons.append("INVENTORY_NOT_FROZEN")
        if facts.get("coverage_unknown") or facts.get("coverage_gap"):
            reasons.append("COVERAGE_UNKNOWN")
        if not facts.get("documentary_scope_current"):
            reasons.append("DOCUMENTARY_SCOPE_NOT_CURRENT")
        if not facts.get("separate_review"):
            reasons.append("SELF_APPROVAL")
    if purpose in {"E4_CITATION_BEHAVIORAL", "E4_CITATION_NEGATIVE_RESULT"}:
        if not facts.get("runtime_scope_current") or facts.get("tuple_changed"):
            reasons.append("RUNTIME_SCOPE_NOT_CURRENT")
        if facts.get("tuple_changed"):
            reasons.append("TUPLE_CHANGE_REQUIRES_NEW_PACKAGE")
        if facts.get("documentary_dependency_absent"):
            reasons.append("BINDING_OFFICIAL_TEXT_NOT_WAIVED")
    if purpose == "E4_CITATION_BEHAVIORAL":
        if not facts.get("package_present"):
            reasons.append("EMPIRICAL_PACKAGE_ABSENT")
        elif facts.get("synthetic_package") or not facts.get("package_qualified"):
            reasons.append("EMPIRICAL_PACKAGE_UNQUALIFIED")
        if facts.get("result") != "VERIFIED_WITHIN_SCOPE":
            reasons.append("EMPIRICAL_RESULT_DOES_NOT_SUPPORT")
    if purpose == "E4_CITATION_NEGATIVE_RESULT":
        if not facts.get("negative_faithful") or facts.get("promotes_claim"):
            reasons.append("NEGATIVE_RESULT_DOES_NOT_PROMOTE")
    if purpose == "EMPIRICAL_TEST_PLANNING" and facts.get("result") == "VERIFIED_WITHIN_SCOPE":
        reasons.append("EMPIRICAL_RESULT_DOES_NOT_SUPPORT")
    if facts.get("needs_second_copy"):
        if not facts.get("primary_ok"):
            reasons.append("SECOND_COPY_PRIMARY_FAILED")
        if not facts.get("second_ok"):
            reasons.append("SECOND_COPY_OTHER_FAILED")
        if not facts.get("version_equivalence_proved"):
            reasons.append("VERSION_EQUIVALENCE_UNPROVED")
        if d_state(facts) != "INDEPENDENT_PATH":
            reasons.append("PATH_NOT_INDEPENDENT")
    if purpose == "CLAIM_RATIFICATION":
        if facts.get("acceptance_created_by_evaluator") or not facts.get("separate_acceptance"):
            reasons.append("ACCEPTANCE_NOT_SELF_GENERATED")
    return (not reasons, reasons)


class EvidencePolicyConsistencyTest(unittest.TestCase):
    def test_protected_and_predecessor_bytes(self) -> None:
        for relative, (expected_hash, expected_len) in PROTECTED.items():
            data = (ROOT / relative).read_bytes()
            self.assertEqual(len(data), expected_len, relative)
            self.assertEqual(hashlib.sha256(data).hexdigest(), expected_hash, relative)
            self.assertNotIn(b"\r\n", data, relative)

    def test_rubric_frozen_before_rows(self) -> None:
        rubric = (PLAN / "TRD-ARCH-03B6.1.1-classification-rubric.md").read_bytes()
        self.assertEqual(hashlib.sha256(rubric).hexdigest(), RUBRIC_SHA)
        text = rubric.decode("utf-8")
        self.assertNotIn("IBKR-CLM-01", text)
        self.assertIn("Current availability is not an input", text)
        self.assertIn("SECOND_COPY_REQUIRED", text)
        matrix = load_json("TRD-ARCH-03B6.1.1-claim-requirement-matrix-revised.json")
        self.assertEqual(matrix["rubric_sha256"], RUBRIC_SHA)
        self.assertTrue(matrix["rubric_frozen_before_row_assignment"])
        self.assertTrue(matrix["availability_not_a_classification_input"])
        self.assertFalse(matrix["inventory_frozen"])
        self.assertFalse(matrix["arch_dec_49_satisfied"])

    def test_forty_one_rows_and_seven_disputes(self) -> None:
        matrix = load_json("TRD-ARCH-03B6.1.1-claim-requirement-matrix-revised.json")
        rows = matrix["rows"]
        self.assertEqual(len(rows), 41)
        self.assertEqual(len({row["id"] for row in rows}), 41)
        self.assertEqual(sum(1 for row in rows if row["kind"] == "claim"), 27)
        self.assertEqual(sum(1 for row in rows if row["kind"] == "e0_research_topic"), 14)
        disputed = {row["id"] for row in rows if row["dispute_retained"]}
        self.assertEqual(disputed, DISPUTED)
        for row in rows:
            self.assertEqual(row["effective_classification"], "UNCLASSIFIED")
            self.assertIn(row["approval_state"], {"PENDING_USER_APPROVAL", "PENDING_DISPUTED"})
            self.assertFalse(row["availability_used_as_input"])
            self.assertNotIn("SECOND_COPY_PENDING", row["rationale_r"])
            e0 = row["requirements_by_purpose"]["E0_DOCUMENTARY_READINESS"]
            self.assertEqual(e0["R"], "SECOND_COPY_REQUIRED")
            self.assertEqual(e0["B"], "NOT_REQUIRED")
            if row["id"] in DISPUTED:
                self.assertEqual(row["approval_state"], "PENDING_DISPUTED")
                self.assertEqual(e0["K"], "ADJUDICATION_REQUIRED")
                self.assertNotEqual(row["current_conflict"], "CLEAR")
        cross = matrix["dimension_counts"]["old_to_new_r_on_e0"]
        self.assertEqual(cross["SECOND_COPY_REQUIRED->SECOND_COPY_REQUIRED"], 35)
        self.assertEqual(cross["SINGLE_OFFICIAL_ALLOWED->SECOND_COPY_REQUIRED"], 6)
        self.assertEqual(matrix["predecessor_count_check"]["documented_claims"], 13)
        self.assertEqual(
            matrix["predecessor_count_check"]["claims_with_obtained_documentation_links"],
            23,
        )

    def test_additions_are_outside_the_41_and_not_frozen(self) -> None:
        matrix = load_json("TRD-ARCH-03B6.1.1-claim-requirement-matrix-revised.json")
        adds = {item["id"]: item for item in matrix["proposed_additions"]}
        self.assertEqual(set(adds), {"T-15", "T-16", "T-17", "T-18", "T-19", "SR-T08-01"})
        historical = {row["id"] for row in matrix["rows"]}
        self.assertTrue(set(adds).isdisjoint(historical))
        self.assertEqual(adds["T-17"]["coverage"], "GAP")
        self.assertEqual(adds["T-18"]["coverage"], "GAP")
        review = (PLAN / "TRD-ARCH-03B6.1.1-inventory-coverage-review.md").read_text(encoding="utf-8")
        self.assertIn("Inventory frozen:** false", review)
        self.assertIn("Read side effects", review)
        self.assertIn("`GAP`", review)

    def test_statuses_unchanged(self) -> None:
        old = load_json("TRD-ARCH-03B6.1-conflict-traceability.json")
        new = load_json("TRD-ARCH-03B6.1.1-conflict-traceability.json")
        self.assertEqual(len(new["primaries"]), 29)
        self.assertEqual(len(new["pairs"]), 29)
        self.assertEqual(len(new["claims"]), 27)
        self.assertEqual(len(new["scenarios"]), 43)
        self.assertEqual(new["adfr_count"], 78)
        self.assertEqual(len(new["manifest_sources"]), 12)
        self.assertEqual(new["verified_pair_count"], 0)
        self.assertFalse(new["arch_dec_49_satisfied"])
        for key in ("primaries", "pairs", "claims", "scenarios", "manifest_sources"):
            self.assertEqual(new[key], old[key])
        self.assertEqual(new["adfr"], old["adfr"])
        self.assertEqual(new["open_findings_preserved"], old["open_findings_preserved"])

    def test_normative_quotes(self) -> None:
        text = (PLAN / "TRD-ARCH-03B6.1.1-supersession-draft-revised.md").read_text(encoding="utf-8")
        self.assertIn(
            "Nur tatsächlich beschaffte, versionierte offizielle IBKR-Primärtexte mit Abrufdatum",
            text,
        )
        self.assertIn("Testumgebungsklasse (Paper/Sandbox/etc.)", text)
        self.assertIn("keinerlei Brokerverbindung/Read", text)
        self.assertIn("Bei Änderung von Produkt, API-Client, Plattform, OS oder Kontomodus", text)
        self.assertIn("ALT-52-A", text)
        self.assertIn("ALT-52-B", text)
        self.assertIn("ALT-53-A", text)
        self.assertIn("ALT-53-B", text)
        self.assertIn("`arch_dec_49_satisfied` stays false", text)
        self.assertNotIn("arch_dec_49_satisfied` = true", text)
        contracts = (PLAN / "TRD-ARCH-03B6.1.1-decision-contracts-revised.md").read_text(encoding="utf-8")
        self.assertIn("does not make D `DEPENDENT_PATH`", contracts)
        self.assertIn("Neither fact makes D `INDEPENDENT_PATH`", contracts)
        self.assertIn("documentary_scope_current", contracts)
        self.assertIn("runtime_scope_current", contracts)
        self.assertIn("proposed_scope_defined", contracts)
        self.assertIn("empirical_package_present", contracts)
        self.assertIn("empirical_package_qualified", contracts)
        self.assertIn("empirical_result_supports_assertion", contracts)
        self.assertIn("research_conflict_disclosed", contracts)
        matrix = (PLAN / "TRD-ARCH-03B6.1.1-purpose-policy-matrix-revised.md").read_text(encoding="utf-8")
        for name in (
            "documentary_scope_current",
            "runtime_scope_current",
            "proposed_scope_defined",
            "second_copy_qualified",
            "version_equivalence_proved",
            "research_conflict_disclosed",
            "conflict_status_clear",
            "BINDING_OFFICIAL_TEXT_NOT_WAIVED",
            "ACCEPTANCE_NOT_SELF_GENERATED",
        ):
            self.assertIn(name, matrix)

    def test_independence_positive_and_negative(self) -> None:
        positive = d_state(
            {
                "has_second": True,
                "same_author": True,
                "dependency_known": True,
                "path_known": True,
                "relevant_dependency": False,
                "distinct_paths_proved": True,
                "relationship_documented": True,
                "separate_review": True,
                "failure_domain": "single-path substitution",
            }
        )
        self.assertEqual(positive, "INDEPENDENT_PATH")
        self.assertEqual(
            d_state(
                {
                    "has_second": True,
                    "common_upstream": True,
                    "relevant_dependency": True,
                    "dependency_known": True,
                    "path_known": True,
                }
            ),
            "DEPENDENT_PATH",
        )
        self.assertEqual(
            d_state({"has_second": True, "dependency_known": False, "path_known": False}),
            "UNKNOWN",
        )
        self.assertEqual(d_state({"has_second": False, "same_author": True}), "NONE")
        self.assertNotEqual(
            d_state({"has_second": True, "same_url": True, "path_known": True, "dependency_known": True}),
            "INDEPENDENT_PATH",
        )
        self.assertNotEqual(
            d_state(
                {
                    "has_second": True,
                    "same_author": True,
                    "dependency_known": True,
                    "path_known": True,
                    "distinct_paths_proved": False,
                }
            ),
            "DEPENDENT_PATH",
        )
        self.assertNotEqual(
            d_state({"has_second": True, "github_404": True, "path_known": True, "dependency_known": True}),
            "INDEPENDENT_PATH",
        )

    def test_second_copy_either_side_fails(self) -> None:
        base = {
            "synthetic": True,
            "requirement_set": ["second_copy_qualified"],
            "applicability": "APPLICABLE",
            "class_approved": True,
            "dimension": "SECOND_COPY_REQUIRED",
            "conflict": "CLEAR",
            "needs_second_copy": True,
            "has_second": True,
            "dependency_known": True,
            "path_known": True,
            "relevant_dependency": False,
            "distinct_paths_proved": True,
            "relationship_documented": True,
            "separate_review": True,
            "failure_domain": "retrieval",
            "version_equivalence_proved": True,
            "primary_ok": True,
            "second_ok": True,
        }
        ok, _ = draft_suitable("E4_CITATION_DOCUMENTARY", base)
        self.assertTrue(ok)
        bad_second = dict(base, second_ok=False)
        ok, reasons = draft_suitable("E4_CITATION_DOCUMENTARY", bad_second)
        self.assertFalse(ok)
        self.assertIn("SECOND_COPY_OTHER_FAILED", reasons)
        bad_first = dict(base, primary_ok=False)
        ok, reasons = draft_suitable("E4_CITATION_DOCUMENTARY", bad_first)
        self.assertFalse(ok)
        self.assertIn("SECOND_COPY_PRIMARY_FAILED", reasons)
        equal_hash_only = dict(base, version_equivalence_proved=False)
        ok, reasons = draft_suitable("E4_CITATION_DOCUMENTARY", equal_hash_only)
        self.assertFalse(ok)
        self.assertIn("VERSION_EQUIVALENCE_UNPROVED", reasons)

    def test_scope_empirical_conflict_and_authorization(self) -> None:
        e0 = {
            "synthetic": True,
            "requirement_set": ["e0"],
            "applicability": "APPLICABLE",
            "class_approved": True,
            "dimension": "SECOND_COPY_REQUIRED",
            "conflict": "CLEAR",
            "inventory_frozen": True,
            "documentary_scope_current": True,
            "runtime_scope_current": False,
            "separate_review": True,
            "needs_second_copy": False,
        }
        ok, _ = draft_suitable("E0_DOCUMENTARY_READINESS", e0)
        self.assertTrue(ok)
        self.assertFalse(e0["runtime_scope_current"])
        runtime = dict(
            e0,
            runtime_scope_current=False,
            package_present=True,
            package_qualified=True,
            result="VERIFIED_WITHIN_SCOPE",
        )
        ok, reasons = draft_suitable("E4_CITATION_BEHAVIORAL", runtime)
        self.assertFalse(ok)
        self.assertIn("RUNTIME_SCOPE_NOT_CURRENT", reasons)
        changed = dict(runtime, runtime_scope_current=True, tuple_changed=True)
        ok, reasons = draft_suitable("E4_CITATION_BEHAVIORAL", changed)
        self.assertFalse(ok)
        self.assertIn("TUPLE_CHANGE_REQUIRES_NEW_PACKAGE", reasons)
        contradicted = dict(
            e0,
            runtime_scope_current=True,
            package_present=True,
            package_qualified=True,
            result="CONTRADICTED",
        )
        ok, reasons = draft_suitable("E4_CITATION_BEHAVIORAL", contradicted)
        self.assertFalse(ok)
        self.assertIn("EMPIRICAL_RESULT_DOES_NOT_SUPPORT", reasons)
        synthetic_pkg = dict(contradicted, result="VERIFIED_WITHIN_SCOPE", synthetic_package=True)
        ok, reasons = draft_suitable("E4_CITATION_BEHAVIORAL", synthetic_pkg)
        self.assertFalse(ok)
        self.assertIn("EMPIRICAL_PACKAGE_UNQUALIFIED", reasons)
        negative = dict(
            e0,
            runtime_scope_current=True,
            negative_faithful=True,
            promotes_claim=False,
        )
        ok, _ = draft_suitable("E4_CITATION_NEGATIVE_RESULT", negative)
        self.assertTrue(ok)
        promoted = dict(negative, promotes_claim=True)
        ok, reasons = draft_suitable("E4_CITATION_NEGATIVE_RESULT", promoted)
        self.assertFalse(ok)
        self.assertIn("NEGATIVE_RESULT_DOES_NOT_PROMOTE", reasons)
        research = {
            "synthetic": True,
            "requirement_set": ["research"],
            "applicability": "APPLICABLE",
            "class_approved": True,
            "dimension": "SECOND_COPY_REQUIRED",
            "conflict": "NOT_CLEAR",
            "research_disclosed": True,
            "non_ratifying": True,
            "asserts_disputed": False,
        }
        ok, _ = draft_suitable("RESEARCH_REFERENCE", research)
        self.assertTrue(ok)
        asserted = dict(research, asserts_disputed=True)
        ok, _ = draft_suitable("DOCUMENTARY_ASSERTION", asserted)
        self.assertFalse(ok)
        unknown = dict(research, conflict="UNKNOWN")
        ok, reasons = draft_suitable("DOCUMENTARY_ASSERTION", unknown)
        self.assertFalse(ok)
        self.assertIn("CONFLICT_NOT_CLEAR", reasons)
        empty = dict(e0, requirement_set=[])
        ok, reasons = draft_suitable("E0_DOCUMENTARY_READINESS", empty)
        self.assertFalse(ok)
        self.assertIn("EMPTY_REQUIREMENT_SET", reasons)
        unapproved = dict(e0, class_approved=False)
        ok, reasons = draft_suitable("E0_DOCUMENTARY_READINESS", unapproved)
        self.assertFalse(ok)
        self.assertIn("UNAPPROVED_CLASS", reasons)
        suitable, _ = draft_suitable("E0_DOCUMENTARY_READINESS", e0)
        self.assertTrue(suitable)
        policy = (PLAN / "TRD-ARCH-03B6.1.1-purpose-policy-matrix-revised.md").read_text(
            encoding="utf-8"
        )
        self.assertIn("`operational_authorization_emitted` stays false", policy)
        self.assertNotIn("operational_authorization_emitted` = true", policy)
        self_accept = {
            "synthetic": True,
            "requirement_set": ["acceptance"],
            "applicability": "APPLICABLE",
            "class_approved": True,
            "dimension": "SECOND_COPY_REQUIRED",
            "conflict": "CLEAR",
            "separate_acceptance": True,
            "acceptance_created_by_evaluator": True,
        }
        ok, reasons = draft_suitable("CLAIM_RATIFICATION", self_accept)
        self.assertFalse(ok)
        self.assertIn("ACCEPTANCE_NOT_SELF_GENERATED", reasons)


if __name__ == "__main__":
    unittest.main()
