//! Synthetic checks for the TRD-ARCH-03B.6.1.1 revised drafts.
//!
//! Fixtures are `SYNTHETIC_NOT_EXTERNAL`. A pass is not ratification, not an
//! E0 or E4 result, and not a broker observation.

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
    assert!(!bytes.contains(&b'\r'), "CR in {}", path.display());
    String::from_utf8(bytes).unwrap_or_else(|error| panic!("utf-8 {}: {error}", path.display()))
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&read_text(path))
        .unwrap_or_else(|error| panic!("json {}: {error}", path.display()))
}

fn d_state(has_second: bool, relevant: bool, path_known: bool, proved: bool) -> &'static str {
    if !has_second {
        return "NONE";
    }
    if relevant {
        return "DEPENDENT_PATH";
    }
    if !path_known {
        return "UNKNOWN";
    }
    if proved {
        "INDEPENDENT_PATH"
    } else {
        "UNKNOWN"
    }
}

#[test]
fn revised_tables_match_the_rubric_and_keep_history() {
    let root = repo_root();
    let plan = root.join("contracts/verification-plans");
    let rubric = read_bytes(&plan.join("TRD-ARCH-03B6.1.1-classification-rubric.md"));
    let rubric_sha = sha256_hex(&rubric);
    assert_eq!(
        rubric_sha,
        "c5801ac7fd7a9775d31c951ee882b63b69415ed7f340e344abf2b98fd71d2e54"
    );
    let rubric_text = String::from_utf8(rubric).unwrap();
    assert!(!rubric_text.contains("IBKR-CLM-01"));
    assert!(rubric_text.contains("Current availability is not an input"));

    let matrix = read_json(&plan.join("TRD-ARCH-03B6.1.1-claim-requirement-matrix-revised.json"));
    assert_eq!(
        matrix["document_role"],
        "NON_RUNTIME_NON_WIRE_DRAFT_CLASSIFICATION"
    );
    assert_eq!(matrix["not_registry_json"], true);
    assert_eq!(matrix["rubric_sha256"], rubric_sha);
    assert_eq!(matrix["rubric_frozen_before_row_assignment"], true);
    assert_eq!(matrix["arch_dec_49_satisfied"], false);
    assert_eq!(matrix["inventory_frozen"], false);
    assert_eq!(matrix["original_row_count"], 41);
    let rows = matrix["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 41);
    let mut disputed = Vec::new();
    for row in rows {
        assert_eq!(row["effective_classification"], "UNCLASSIFIED");
        assert_eq!(row["availability_used_as_input"], false);
        assert_eq!(
            row["requirements_by_purpose"]["E0_DOCUMENTARY_READINESS"]["R"],
            "SECOND_COPY_REQUIRED"
        );
        if row["dispute_retained"].as_bool() == Some(true) {
            disputed.push(row["id"].as_str().unwrap().to_string());
            assert_eq!(row["approval_state"], "PENDING_DISPUTED");
        }
    }
    assert_eq!(
        disputed,
        vec![
            "IBKR-CLM-01",
            "IBKR-CLM-04",
            "IBKR-CLM-11",
            "T-04",
            "T-05",
            "T-07",
            "T-09",
        ]
    );
    let cross = &matrix["dimension_counts"]["old_to_new_r_on_e0"];
    assert_eq!(cross["SECOND_COPY_REQUIRED->SECOND_COPY_REQUIRED"], 35);
    assert_eq!(cross["SINGLE_OFFICIAL_ALLOWED->SECOND_COPY_REQUIRED"], 6);

    let old = read_json(&plan.join("TRD-ARCH-03B6.1-conflict-traceability.json"));
    let new = read_json(&plan.join("TRD-ARCH-03B6.1.1-conflict-traceability.json"));
    assert_eq!(new["not_registry_json"], true);
    assert_eq!(new["primaries"], old["primaries"]);
    assert_eq!(new["pairs"], old["pairs"]);
    assert_eq!(new["claims"], old["claims"]);
    assert_eq!(new["scenarios"], old["scenarios"]);
    assert_eq!(new["adfr"], old["adfr"]);
    assert_eq!(new["verified_pair_count"], 0);
    assert_eq!(new["arch_dec_49_satisfied"], false);

    let decisions = read_bytes(&root.join("contracts/decisions/ARCH-DEC-49-bis-62-2026-11-15.md"));
    assert_eq!(
        sha256_hex(&decisions),
        "5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648"
    );
    let registry = read_json(&root.join("contracts/registry/registry.json"));
    assert_eq!(registry["registry_status"], "SKELETON_NOT_CANONICAL");
    assert_eq!(registry["part_b"], "NO-GO");
    assert_eq!(registry["live_trading_authorized"], false);

    let supersession = read_text(&plan.join("TRD-ARCH-03B6.1.1-supersession-draft-revised.md"));
    assert!(supersession.contains("ALT-52-A"));
    assert!(supersession.contains("ALT-53-B"));
    assert!(
        supersession
            .contains("Bei Änderung von Produkt, API-Client, Plattform, OS oder Kontomodus")
    );
    assert!(supersession.contains("`arch_dec_49_satisfied` stays false"));
}

fn second_copy_ok(primary_ok: bool, second_ok: bool, equivalence_proved: bool) -> bool {
    primary_ok && second_ok && equivalence_proved
}

#[test]
fn synthetic_path_and_second_copy_rules_do_not_authorize() {
    assert_eq!(d_state(true, false, true, true), "INDEPENDENT_PATH");
    assert_eq!(d_state(true, true, true, true), "DEPENDENT_PATH");
    assert_eq!(d_state(true, false, false, false), "UNKNOWN");
    assert_eq!(d_state(false, false, true, false), "NONE");
    assert!(second_copy_ok(true, true, true));
    assert!(!second_copy_ok(true, false, true));
    assert!(!second_copy_ok(false, true, true));
    assert!(!second_copy_ok(true, true, false));
    let policy =
        read_text(&repo_root().join(
            "contracts/verification-plans/TRD-ARCH-03B6.1.1-purpose-policy-matrix-revised.md",
        ));
    assert!(policy.contains("`operational_authorization_emitted` stays false"));
    assert!(!policy.contains("E0 completion would authorize E1"));
}
