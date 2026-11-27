//! Synthetic fixtures for the TRD-ARCH-03B.6.1 decision-contract draft.
//!
//! Every snapshot in this file is `SYNTHETIC_NOT_EXTERNAL`. A passing check is
//! not an IBKR verification, not acceptance of the 29 primaries, and not a
//! stage release. The evaluator is a fixture. It is not a production policy
//! engine. No socket is opened by this test.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use sha2::{Digest, Sha256};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sha256_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push(char::from(HEX[usize::from(byte >> 4)]));
        out.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    out
}

fn read_bytes(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn read_text(path: &Path) -> String {
    let bytes = read_bytes(path);
    assert!(
        !bytes.starts_with(&[0xEF, 0xBB, 0xBF]),
        "BOM in {}",
        path.display()
    );
    assert!(!bytes.contains(&b'\r'), "CR in {}", path.display());
    String::from_utf8(bytes).unwrap_or_else(|error| panic!("utf-8 {}: {error}", path.display()))
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&read_text(path))
        .unwrap_or_else(|error| panic!("json {}: {error}", path.display()))
}

#[derive(Clone)]
struct Snap {
    authenticity: &'static str,
    integrity: &'static str,
    document_version: &'static str,
    publication_version: &'static str,
    runtime_tuple: &'static str,
    acquisition: &'static str,
    conflict: &'static str,
    classification: &'static str,
    applicability: &'static str,
    inventory_approved: bool,
    inventory_complete: bool,
    missing_item: bool,
    empty_requirements: bool,
    passage_mapped: bool,
    separate_review: bool,
    separate_acceptance: bool,
    self_approval: bool,
    scope_current: bool,
    limitations_explicit: bool,
    observation: &'static str,
    empirical_package: bool,
    synthetic_observation: bool,
    oracle_limits: bool,
    counterevidence: bool,
    capture_authorized: bool,
    asserts_behavior: bool,
    universal_guarantee: bool,
    tuple_changed: bool,
    purpose: &'static str,
}

fn documentary_ready() -> Snap {
    Snap {
        authenticity: "ESTABLISHED",
        integrity: "HASH_VERIFIED",
        document_version: "PINNED",
        publication_version: "PINNED",
        runtime_tuple: "UNKNOWN",
        acquisition: "NONE",
        conflict: "CLEAR",
        classification: "SINGLE_OFFICIAL_ALLOWED",
        applicability: "TRUE",
        inventory_approved: true,
        inventory_complete: true,
        missing_item: false,
        empty_requirements: false,
        passage_mapped: true,
        separate_review: true,
        separate_acceptance: false,
        self_approval: false,
        scope_current: true,
        limitations_explicit: true,
        observation: "NOT_EXECUTED",
        empirical_package: false,
        synthetic_observation: false,
        oracle_limits: true,
        counterevidence: true,
        capture_authorized: false,
        asserts_behavior: false,
        universal_guarantee: false,
        tuple_changed: false,
        purpose: "E0_COMPLETION",
    }
}

fn push_if(reasons: &mut Vec<&'static str>, failed: bool, code: &'static str) {
    if failed {
        reasons.push(code);
    }
}

fn redundancy(snap: &Snap, reasons: &mut Vec<&'static str>) {
    if snap.classification.is_empty() || snap.classification == "UNCLASSIFIED" {
        reasons.push("UNCLASSIFIED_REDUNDANCY");
    }
    if snap.applicability != "TRUE" {
        reasons.push("UNKNOWN_APPLICABILITY");
    }
    if snap.classification == "SECOND_COPY_REQUIRED" && snap.acquisition != "INDEPENDENT_PATH" {
        reasons.push("SECOND_COPY_UNSATISFIED");
    }
}

fn evidence_common(snap: &Snap, reasons: &mut Vec<&'static str>, require_inventory: bool) {
    if snap.empty_requirements {
        reasons.push("EMPTY_REQUIREMENT_SET");
    }
    if require_inventory {
        push_if(reasons, !snap.inventory_approved, "MISSING_EVIDENCE");
        push_if(reasons, !snap.inventory_complete, "MISSING_EVIDENCE");
        push_if(reasons, snap.missing_item, "MISSING_EVIDENCE");
    }
    push_if(reasons, !snap.passage_mapped, "MISSING_EVIDENCE");
    match snap.authenticity {
        "ESTABLISHED" => {}
        "REJECTED" => reasons.push("INVALID_EVIDENCE"),
        _ => reasons.push("AUTHENTICITY_NOT_ESTABLISHED"),
    }
    match snap.integrity {
        "HASH_VERIFIED" => {}
        "HASH_MISMATCH" => reasons.push("INTEGRITY_FAILED"),
        "BYTES_UNAVAILABLE" => reasons.push("MISSING_EVIDENCE"),
        _ => reasons.push("UNKNOWN_EVIDENCE"),
    }
    push_if(
        reasons,
        snap.document_version != "PINNED",
        "VERSION_UNBOUND",
    );
    push_if(
        reasons,
        snap.publication_version != "PINNED",
        "VERSION_UNBOUND",
    );
    if snap.tuple_changed || !snap.scope_current {
        reasons.push("SCOPE_NOT_CURRENT");
    }
    if snap.tuple_changed {
        reasons.push("TUPLE_CHANGE_REQUIRES_NEW_PACKAGE");
        // The purpose label is recorded and does not waive the tuple rule.
        assert!(!snap.purpose.is_empty());
    }
    push_if(reasons, !snap.limitations_explicit, "UNKNOWN_EVIDENCE");
    if snap.conflict != "CLEAR" {
        reasons.push("CONFLICT_NOT_CLEAR");
    }
    redundancy(snap, reasons);
    push_if(reasons, !snap.separate_review, "REVIEW_MISSING");
    if snap.universal_guarantee {
        reasons.push("UNIVERSAL_GUARANTEE_FORBIDDEN");
    }
}

fn e0_readiness(snap: &Snap) -> Vec<&'static str> {
    let mut reasons = Vec::new();
    evidence_common(snap, &mut reasons, true);
    reasons
}

fn e0_completion(snap: &Snap) -> Vec<&'static str> {
    let mut reasons = e0_readiness(snap);
    if snap.self_approval {
        reasons.push("SELF_APPROVAL");
    }
    if !snap.separate_acceptance || snap.self_approval {
        reasons.push("ACCEPTANCE_MISSING");
    }
    reasons
}

fn e4_documentary(snap: &Snap) -> Vec<&'static str> {
    let mut reasons = Vec::new();
    evidence_common(snap, &mut reasons, false);
    if snap.asserts_behavior {
        reasons.push("BEHAVIOR_NOT_FROM_DOCUMENT");
    }
    reasons
}

fn e4_runtime(snap: &Snap) -> Vec<&'static str> {
    let mut reasons = e4_documentary(snap);
    if snap.runtime_tuple != "PINNED" {
        reasons.push("VERSION_UNBOUND");
    }
    if snap.synthetic_observation {
        reasons.push("SYNTHETIC_NOT_EMPIRICAL");
    }
    if !snap.empirical_package || snap.synthetic_observation {
        reasons.push("EMPIRICAL_PACKAGE_ABSENT");
    }
    push_if(&mut reasons, !snap.oracle_limits, "UNKNOWN_EVIDENCE");
    push_if(&mut reasons, !snap.counterevidence, "UNKNOWN_EVIDENCE");
    push_if(&mut reasons, !snap.capture_authorized, "MISSING_EVIDENCE");
    if snap.self_approval {
        reasons.push("SELF_APPROVAL");
    }
    if !snap.separate_acceptance || snap.self_approval {
        reasons.push("ACCEPTANCE_MISSING");
    }
    reasons
}

fn authorization_emitted(_snap: &Snap) -> bool {
    false
}

fn e4_execution_authorized(_snap: &Snap) -> bool {
    false
}

fn denies(reasons: &[&str]) -> bool {
    !reasons.is_empty()
}

const PROTECTED: &[(&str, &str, u64)] = &[
    (
        "contracts/registry/registry.json",
        "7abed2af5363726403175c6524bd7a4d05d36b8735ad48442fc26941f8d98197",
        44332,
    ),
    (
        "contracts/source-manifest.json",
        "82b205d27172ad234d46cfa2a59f0f4785128dd7a6282dea1aab32b412fc2808",
        17945,
    ),
    (
        "contracts/sources/ADFR-Consolidated-v1.0.json",
        "272a6dabdb411701a25dd708577dbb498c7a7cd2754d83c612e85454a178a1d5",
        29880,
    ),
    (
        "contracts/sources/ADFR-Consolidated-v1.0.csv",
        "b5577302650e3d497465b93063d149313ec1197a38ddad3a9e7a6f223757ec32",
        13138,
    ),
    (
        "contracts/decisions/ARCH-DEC-49-bis-62-2026-11-15.md",
        "5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648",
        51486,
    ),
    (
        "contracts/verification-plans/TRD-ARCH-03B4-ibkr-verification-protocol.md",
        "70eea6d1ab6047c56baed77f5ee42631c7ed4da348a2c4387796334a1335530c",
        8773,
    ),
    (
        "contracts/verification-plans/TRD-ARCH-03B5.1-acquisition-register.json",
        "93453bb5db9b7436b2acb4b8786d81e3c56b5ab534cbe891d69a0185e03f1cce",
        56071,
    ),
    (
        "contracts/verification-plans/TRD-ARCH-03B5.2-claim-scenario-corroboration.json",
        "77e895cf01d958eb62b5490a6ce95513622be84fa01e4a7ef09a71587a7ef765",
        47701,
    ),
    (
        "contracts/verification-plans/TRD-ARCH-03B5.3-pair-evaluation.json",
        "187ca4b2efd9adbe79d72006f746f54a464c4a3d37fb64933c0279ff640d7c75",
        40367,
    ),
];

#[test]
fn synthetic_contract_fixtures_fail_closed_and_do_not_authorize() {
    let ready = documentary_ready();
    assert!(
        e0_readiness(&ready).is_empty(),
        "A03B61-T23 {:?}",
        e0_readiness(&ready)
    );
    assert_eq!(ready.observation, "NOT_EXECUTED");
    assert_eq!(ready.runtime_tuple, "UNKNOWN");
    assert!(denies(&e0_completion(&ready)), "acceptance is separate");
    assert!(!authorization_emitted(&ready));
    assert!(!e4_execution_authorized(&ready));

    let mut cited = ready.clone();
    cited.inventory_approved = false;
    cited.purpose = "E4_CITATION";
    assert!(
        e4_documentary(&cited).is_empty(),
        "A03B61-T24 {:?}",
        e4_documentary(&cited)
    );
    cited.asserts_behavior = true;
    assert!(
        e4_documentary(&cited).contains(&"BEHAVIOR_NOT_FROM_DOCUMENT"),
        "A03B61-T24"
    );

    let mut runtime = documentary_ready();
    runtime.runtime_tuple = "PINNED";
    runtime.acquisition = "INDEPENDENT_PATH";
    runtime.classification = "SECOND_COPY_REQUIRED";
    runtime.empirical_package = true;
    runtime.capture_authorized = true;
    runtime.separate_acceptance = true;
    runtime.purpose = "E4_CITATION";
    assert!(
        e4_runtime(&runtime).is_empty(),
        "{:?}",
        e4_runtime(&runtime)
    );
    assert!(!e4_execution_authorized(&runtime));
    assert!(!authorization_emitted(&runtime), "A03B61-T19");

    let mut missing_bytes = documentary_ready();
    missing_bytes.integrity = "BYTES_UNAVAILABLE";
    assert!(
        e0_readiness(&missing_bytes).contains(&"MISSING_EVIDENCE"),
        "A03B61-T01"
    );

    let mut tampered = documentary_ready();
    tampered.integrity = "HASH_MISMATCH";
    assert!(
        e0_readiness(&tampered).contains(&"INTEGRITY_FAILED"),
        "A03B61-T02"
    );

    let mut tls_only = documentary_ready();
    tls_only.authenticity = "UNKNOWN";
    assert!(
        e0_readiness(&tls_only).contains(&"AUTHENTICITY_NOT_ESTABLISHED"),
        "A03B61-T03"
    );

    let mut missing_version = documentary_ready();
    missing_version.document_version = "UNKNOWN";
    assert!(
        e0_readiness(&missing_version).contains(&"VERSION_UNBOUND"),
        "A03B61-T04"
    );
    let mut partial = documentary_ready();
    partial.publication_version = "PARTIALLY_BOUND";
    assert!(e0_readiness(&partial).contains(&"VERSION_UNBOUND"));

    let mut same_url = documentary_ready();
    same_url.classification = "SECOND_COPY_REQUIRED";
    same_url.acquisition = "NONE";
    assert!(
        e0_readiness(&same_url).contains(&"SECOND_COPY_UNSATISFIED"),
        "A03B61-T05"
    );

    let mut shared = documentary_ready();
    shared.classification = "SECOND_COPY_REQUIRED";
    shared.acquisition = "DEPENDENT_PATH";
    assert!(
        e0_readiness(&shared).contains(&"SECOND_COPY_UNSATISFIED"),
        "A03B61-T06"
    );

    let mut missing_page = documentary_ready();
    missing_page.integrity = "BYTES_UNAVAILABLE";
    missing_page.acquisition = "NONE";
    missing_page.classification = "SECOND_COPY_REQUIRED";
    assert!(
        e0_readiness(&missing_page).contains(&"MISSING_EVIDENCE"),
        "A03B61-T07"
    );
    assert!(e0_readiness(&missing_page).contains(&"SECOND_COPY_UNSATISFIED"));

    let mut unknown_class = documentary_ready();
    unknown_class.classification = "UNCLASSIFIED";
    assert!(
        e0_readiness(&unknown_class).contains(&"UNCLASSIFIED_REDUNDANCY"),
        "A03B61-T08"
    );

    let mut missing_item = documentary_ready();
    missing_item.missing_item = true;
    assert!(
        e0_readiness(&missing_item).contains(&"MISSING_EVIDENCE"),
        "A03B61-T09"
    );

    let mut empty = documentary_ready();
    empty.empty_requirements = true;
    assert!(
        e0_readiness(&empty).contains(&"EMPTY_REQUIREMENT_SET"),
        "A03B61-T10"
    );

    let mut unknown_conflict = documentary_ready();
    unknown_conflict.conflict = "ABSENT";
    assert!(
        e0_readiness(&unknown_conflict).contains(&"CONFLICT_NOT_CLEAR"),
        "A03B61-T11"
    );
    let mut open_conflict = documentary_ready();
    open_conflict.conflict = "NOT_CLEAR";
    assert!(e0_readiness(&open_conflict).contains(&"CONFLICT_NOT_CLEAR"));

    let mut unknown_applicability = documentary_ready();
    unknown_applicability.applicability = "UNKNOWN";
    assert!(
        e0_readiness(&unknown_applicability).contains(&"UNKNOWN_APPLICABILITY"),
        "A03B61-T12"
    );

    let mut no_review = documentary_ready();
    no_review.separate_review = false;
    assert!(
        e0_readiness(&no_review).contains(&"REVIEW_MISSING"),
        "A03B61-T13"
    );

    let mut no_tuple = documentary_ready();
    no_tuple.runtime_tuple = "UNKNOWN";
    no_tuple.empirical_package = false;
    assert!(
        e4_runtime(&no_tuple).contains(&"VERSION_UNBOUND"),
        "A03B61-T14"
    );
    assert!(e4_runtime(&no_tuple).contains(&"EMPIRICAL_PACKAGE_ABSENT"));
    assert!(e0_readiness(&no_tuple).is_empty(), "A03B61-T23");

    for purpose in [
        "RESEARCH_REFERENCE",
        "DOCUMENTARY_ASSERTION",
        "E0_COMPLETION",
    ] {
        let mut changed = documentary_ready();
        changed.tuple_changed = true;
        changed.scope_current = true;
        changed.purpose = purpose;
        let reasons = e0_readiness(&changed);
        assert!(
            reasons.contains(&"TUPLE_CHANGE_REQUIRES_NEW_PACKAGE"),
            "A03B61-T15 {purpose} {reasons:?}"
        );
        assert!(reasons.contains(&"SCOPE_NOT_CURRENT"));
    }

    let mut synthetic = documentary_ready();
    synthetic.synthetic_observation = true;
    synthetic.observation = "VERIFIED_WITHIN_SCOPE";
    synthetic.empirical_package = true;
    synthetic.runtime_tuple = "PINNED";
    synthetic.capture_authorized = true;
    synthetic.separate_acceptance = true;
    assert!(
        e4_runtime(&synthetic).contains(&"SYNTHETIC_NOT_EMPIRICAL"),
        "A03B61-T16"
    );

    let mut absent_package = documentary_ready();
    absent_package.runtime_tuple = "PINNED";
    absent_package.empirical_package = false;
    absent_package.capture_authorized = true;
    absent_package.separate_acceptance = true;
    assert!(
        e4_runtime(&absent_package).contains(&"EMPIRICAL_PACKAGE_ABSENT"),
        "A03B61-T17"
    );

    let mut universal = runtime.clone();
    universal.universal_guarantee = true;
    assert!(
        e4_runtime(&universal).contains(&"UNIVERSAL_GUARANTEE_FORBIDDEN"),
        "A03B61-T18"
    );

    let mut all_true = runtime.clone();
    all_true.purpose = "OPERATIONAL_AUTHORIZATION";
    assert!(e4_runtime(&all_true).is_empty());
    assert!(!authorization_emitted(&all_true), "A03B61-T19");
    assert!(!e4_execution_authorized(&all_true));

    let mut self_approved = documentary_ready();
    self_approved.separate_acceptance = true;
    self_approved.self_approval = true;
    assert!(
        e0_completion(&self_approved).contains(&"SELF_APPROVAL"),
        "A03B61-T20"
    );
    assert!(e0_completion(&self_approved).contains(&"ACCEPTANCE_MISSING"));
}

#[test]
fn draft_projection_preserves_historical_status_and_hashes() {
    let root = repo_root();
    let plan = root.join("contracts/verification-plans");
    let matrix = read_json(&plan.join("TRD-ARCH-03B6.1-claim-requirement-matrix.json"));
    let trace = read_json(&plan.join("TRD-ARCH-03B6.1-conflict-traceability.json"));
    assert_eq!(matrix["status"], "DRAFT_NOT_RATIFIED");
    assert_eq!(matrix["not_registry_json"], true);
    assert_eq!(matrix["not_a_schema"], true);
    assert_eq!(matrix["policy_in_force"], false);
    assert_eq!(matrix["supersession_decided"], false);
    assert_eq!(matrix["arch_dec_49_satisfied"], false);
    assert_eq!(matrix["arch_dec_63_assigned"], false);
    assert_eq!(matrix["proposed_ids_63_through_74_allocated"], false);
    assert_eq!(
        matrix["effective_classification_until_approval"],
        "UNCLASSIFIED"
    );
    assert_eq!(matrix["no_current_e0_or_e4_pass"], true);
    assert_eq!(matrix["predecessor_count_check"]["documented_claims"], 13);
    assert_eq!(
        matrix["predecessor_count_check"]["claims_with_obtained_documentation_links"],
        23
    );
    assert_eq!(
        matrix["predecessor_count_check"]["predecessor_confirms_both_counts"],
        true
    );
    let claims = matrix["claims"].as_array().unwrap();
    let topics = matrix["e0_inventory_requirements"].as_array().unwrap();
    assert_eq!(claims.len(), 27);
    assert_eq!(topics.len(), 14);
    for row in claims.iter().chain(topics.iter()) {
        let class = row["proposed_classification"].as_str().unwrap();
        assert!(
            class == "SINGLE_OFFICIAL_ALLOWED" || class == "SECOND_COPY_REQUIRED",
            "{class}"
        );
        assert_eq!(
            row["effective_classification_until_approval"],
            "UNCLASSIFIED"
        );
        assert_eq!(row["current_e0_suitability"], "NOT_SUITABLE");
        assert_eq!(row["current_e4_citation"], "NOT_SUITABLE");
        assert_eq!(row["status_upgraded"], false);
        assert!(!row["rationale"].as_str().unwrap().is_empty());
    }
    assert_eq!(
        claims
            .iter()
            .filter(|row| row["historical_hypothesis_status"]
                == "DOCUMENTED_CLAIM_NOT_EMPIRICALLY_VERIFIED")
            .count(),
        13
    );
    assert_eq!(
        claims
            .iter()
            .filter(|row| row["historical_documentation_class"] == "OFFICIAL_DOCUMENTATION_OBTAINED")
            .count(),
        23
    );

    assert_eq!(trace["primary_count"], 29);
    assert_eq!(trace["pair_count"], 29);
    assert_eq!(trace["claim_count"], 27);
    assert_eq!(trace["scenario_count"], 43);
    assert_eq!(trace["adfr_count"], 78);
    assert_eq!(trace["manifest_source_count"], 12);
    assert_eq!(trace["verified_pair_count"], 0);
    assert_eq!(trace["second_copy_pending_count"], 29);
    assert_eq!(trace["arch_dec_49_satisfied"], false);
    assert_eq!(trace["arch_dec_60_superseded"], false);
    assert_eq!(trace["arch_dec_63_assigned"], false);
    assert_eq!(trace["reads_approved"], "NO_READS_APPROVED");
    assert_eq!(trace["registry_status"], "SKELETON_NOT_CANONICAL");
    assert_eq!(trace["part_b"], "NO-GO");
    assert_eq!(trace["live_trading_authorized"], false);
    assert_eq!(trace["broker_uniqueness_evidence"], "EVIDENCE_PENDING");
    assert_eq!(trace["primaries"].as_array().unwrap().len(), 29);
    assert_eq!(trace["pairs"].as_array().unwrap().len(), 29);
    assert_eq!(trace["claims"].as_array().unwrap().len(), 27);
    assert_eq!(trace["scenarios"].as_array().unwrap().len(), 43);
    assert_eq!(trace["adfr"]["entries"].as_array().unwrap().len(), 78);
    assert_eq!(trace["manifest_sources"].as_array().unwrap().len(), 12);
    assert!(
        trace["primaries"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["pair_status"] == "SECOND_COPY_PENDING"
                && row["status_upgraded"] == false)
    );
    assert!(trace["claims"].as_array().unwrap().iter().all(|row| {
        row["execution"] == "NOT_EXECUTED"
            && row["evidence"] == "EXTERNAL_EVIDENCE_PENDING"
            && row["status_upgraded"] == false
    }));
    assert!(trace["scenarios"].as_array().unwrap().iter().all(|row| {
        row["execution"] == "NOT_EXECUTED"
            && row["evidence"] == "EXTERNAL_EVIDENCE_PENDING"
            && row["status_upgraded"] == false
    }));
    assert!(
        trace["adfr"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["verification"] == "NOT_VERIFIED" && row["status_upgraded"] == false)
    );
    assert_eq!(trace["adfr"]["superseded"], "ADFR-CROSS-005");
    assert_eq!(trace["adfr"]["successor"], "ADFR-CR-B10-001");
    assert_eq!(trace["adfr"]["changed"], false);
    assert_eq!(trace["questions"].as_array().unwrap().len(), 12);
    assert!(
        trace["questions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| { row["allocated"] == false && row["selection_is_ratification"] == false })
    );

    let contracts = read_text(&plan.join("TRD-ARCH-03B6.1-decision-contracts.md"));
    let matrix_text = read_text(&plan.join("TRD-ARCH-03B6.1-purpose-policy-matrix.md"));
    let supersession = read_text(&plan.join("TRD-ARCH-03B6.1-supersession-draft.md"));
    assert!(contracts.contains("DRAFT_NOT_RATIFIED"));
    assert!(contracts.contains("NON_RUNTIME_NON_WIRE"));
    assert!(contracts.contains("Not allocated"));
    assert!(contracts.contains("HASH_MISMATCH"));
    assert!(contracts.contains("PARTIALLY_BOUND"));
    assert!(contracts.contains("DEPENDENT_PATH"));
    assert!(contracts.contains("UNASSESSED"));
    assert!(supersession.contains("ARCH-DEC-60 is not superseded"));
    assert!(supersession.contains("supersession_decided` = false"));
    assert!(matrix_text.contains("inventory_approved_frozen"));
    assert!(matrix_text.contains("An empirical run is not an input"));
    assert!(matrix_text.contains("It may not state that the broker behaved that way"));
    assert!(!contracts.contains("hereby ratified"));
    assert!(!supersession.contains("hereby ratified"));

    for (relative, expected_hash, expected_len) in PROTECTED {
        let bytes = read_bytes(&root.join(relative));
        assert_eq!(bytes.len() as u64, *expected_len, "A03B61-T22 {relative}");
        assert_eq!(sha256_hex(&bytes), *expected_hash, "A03B61-T21 {relative}");
    }
    let archive = root
        .join("research-archive/custody-exports/ibkr-public-docs-primary-v1.ibkr-custody-pack.zip");
    if archive.is_file() {
        let bytes = read_bytes(&archive);
        assert_eq!(bytes.len(), 736238);
        assert_eq!(
            sha256_hex(&bytes),
            "c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e"
        );
    }
    if !archive.is_file() {
        assert!(
            contracts.contains("Missing bytes fail closed")
                || contracts.contains("BYTES_UNAVAILABLE"),
            "A03B61-T01"
        );
    }

    for source in trace["consulted_sources"].as_array().unwrap() {
        let relative = source["path"].as_str().unwrap();
        let path = root.join(relative);
        if relative.ends_with(".zip") && !path.is_file() {
            continue;
        }
        let bytes = read_bytes(&path);
        assert_eq!(
            bytes.len() as u64,
            source["bytes"].as_u64().unwrap(),
            "{relative}"
        );
        assert_eq!(
            sha256_hex(&bytes),
            source["sha256"].as_str().unwrap(),
            "{relative}"
        );
    }
}
