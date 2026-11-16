//! Documentation checks for TRD-ARCH-03B.5.2 corroboration and offline custody.
//!
//! A passing check is not an IBKR verification, not a broker read, and not a
//! uniqueness or completeness result. Metadata can validate when the ignored
//! archive is absent. That result is `ARCHIVED_BYTES_NOT_AVAILABLE`.

use std::collections::BTreeSet;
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

fn read_json(path: &Path) -> Value {
    let bytes = read_bytes(path);
    assert!(
        !bytes.starts_with(&[0xEF, 0xBB, 0xBF]),
        "BOM in {}",
        path.display()
    );
    assert!(!bytes.contains(&b'\r'), "CR in {}", path.display());
    serde_json::from_slice(&bytes)
        .unwrap_or_else(|error| panic!("json {}: {error}", path.display()))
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
        "contracts/decisions/ARCH-DEC-01-bis-03-2026-11-15.md",
        "9f946806667a3700cb45d5033e509355aeefc60d2216262647f2dbbae034e30a",
        9761,
    ),
    (
        "contracts/decisions/ARCH-DEC-04-bis-08-2026-11-15.md",
        "af2cd4b5c35912fe97d3a8ea36c459259aabf0a7b7d54657fdb7b7bce6149ddc",
        13679,
    ),
    (
        "contracts/decisions/ARCH-DEC-09-bis-20-2026-11-15.md",
        "ddaffca4b9d1d69c430a3241db14460e49adf1e8d54a33ac9f0f07b5b957a7a2",
        24820,
    ),
    (
        "contracts/decisions/ARCH-DEC-21-bis-34-2026-11-15.md",
        "a3afc65a0e1a965ac85a9015acc60da858be0ee57ffe104098f2cf56407e5b07",
        31894,
    ),
    (
        "contracts/decisions/ARCH-DEC-35-bis-48-2026-11-15.md",
        "5c16bc15b2a67fac16f476437d998de834ce823972f40f584647bf607e26b4f5",
        48595,
    ),
    (
        "contracts/decisions/ARCH-DEC-49-bis-62-2026-11-15.md",
        "5400a7d65d30a144f5369e8683533087aa63d3d06775f0b566f0cb3f61904648",
        51486,
    ),
    (
        "contracts/verification-plans/TRD-ARCH-03B5.1-acquisition-register.json",
        "93453bb5db9b7436b2acb4b8786d81e3c56b5ab534cbe891d69a0185e03f1cce",
        56071,
    ),
    (
        "contracts/verification-plans/TRD-ARCH-03B5.1-research-register.json",
        "593edb3b91b906c57e07f25f3ec4e8e6d85abb2dde36ee159c3946563aaab391",
        73636,
    ),
    (
        "contracts/verification-plans/TRD-ARCH-03B5.1-host-allowlist.json",
        "702bad6d97ecd1adb515bf4defc5a29cad3ed2e10653c13049c191b65b4c010d",
        8760,
    ),
    (
        "docs/architecture/TRD-ARCH-03B.5.1-report.md",
        "3d681897d8ade9561562bdaa48c5059b99de6eefd998c6816aeb60c5fccce3b6",
        15647,
    ),
];

#[test]
fn corroboration_and_offline_custody_stay_narrow() {
    let root = repo_root();
    let plan = root.join("contracts/verification-plans");
    let auth = String::from_utf8(read_bytes(
        &plan.join("TRD-ARCH-03B5.2-limited-e0-authorization.md"),
    ))
    .expect("authorization utf-8");
    assert!(!auth.contains('\r'));
    assert!(auth.contains("2026-11-16"));
    assert!(auth.contains("GO_LIMITED_PUBLIC_DOCS_ONLY"));
    assert!(auth.contains("E1 offline fixtures and replay | STOP"));
    assert!(auth.contains("E2 broker reads | STOP"));
    assert!(auth.contains("E3 broker fault injection and order experiments | STOP"));
    assert!(auth.contains("E4 adjudication and ratification | STOP"));
    assert!(auth.contains("not a design-policy ratification"));
    assert!(!auth.contains("## ARCH-DEC-63"));
    let amendment = String::from_utf8(read_bytes(
        &plan.join("TRD-ARCH-03B5.2-proposed-allowlist-amendment.md"),
    ))
    .expect("amendment utf-8");
    assert!(amendment.contains("does not authorize a network request"));
    assert!(amendment.contains("github.com"));
    assert!(amendment.contains("NOT_AUTHORIZED"));

    let pairs = read_json(&plan.join("TRD-ARCH-03B5.2-source-pair-adjudication.json"));
    assert_eq!(
        pairs["document_role"],
        "NON_RUNTIME_NON_WIRE_SOURCE_PAIR_ADJUDICATION"
    );
    assert_eq!(pairs["complete_independent_pairs"], 0);
    assert_eq!(pairs["pair_count"], 29);
    assert_eq!(pairs["network_requests_this_task"], 0);
    assert_eq!(pairs["arch_dec_49_satisfied"], false);
    assert_eq!(pairs["arch_dec_63_assigned"], false);
    assert_eq!(pairs["new_arch_dec_assigned"], false);
    assert_eq!(
        pairs["independence_policy"],
        "INDEPENDENCE_ADJUDICATION_PENDING"
    );
    assert_eq!(pairs["reads_approved"], "NO_READS_APPROVED");
    assert_eq!(pairs["stage_e0_general"], "STOP");
    for stage in ["stage_e1", "stage_e2", "stage_e3", "stage_e4"] {
        assert_eq!(pairs[stage], "STOP");
    }
    let rows = pairs["pairs"].as_array().expect("pairs");
    assert_eq!(rows.len(), 29);
    let mut ids = BTreeSet::new();
    let mut saw_same_url = false;
    for row in rows {
        let id = row["primary_source_id"].as_str().unwrap();
        assert!(ids.insert(id.to_string()), "duplicate {id}");
        assert_eq!(row["result"], "SECOND_COPY_PENDING");
        assert_ne!(row["result"], "COMPLETE_INDEPENDENT_PAIR");
        assert!(row["candidate_second_source_id"].is_null());
        assert!(row["second_route"].is_null());
        assert_eq!(row["version_identity_basis"], "UNRECORDED");
        assert_eq!(row["review_required"], true);
        assert_eq!(row["primary_sha256"].as_str().unwrap().len(), 64);
        let route = row["primary_retrieval_route"].as_str().unwrap();
        assert!(route.starts_with("https://www.interactivebrokers.com/docs"));
        for rejected in row["rejected_candidates"].as_array().unwrap() {
            assert_eq!(rejected["acceptable_independent_copy"], false);
            let class = rejected["class"].as_str().unwrap();
            assert!(class == "SAME_URL_REPEAT" || class == "SAME_ORIGIN_ALTERNATE_FORMAT");
            if class == "SAME_URL_REPEAT" {
                saw_same_url = true;
            }
        }
    }
    assert_eq!(ids.len(), 29);
    assert!(saw_same_url, "same-URL repeat must be rejected");
    assert!(ids.contains("SRC-03B51-001"));
    assert!(ids.contains("SRC-03B51-029"));

    let routes = read_json(&plan.join("TRD-ARCH-03B5.2-route-provenance.json"));
    assert_eq!(routes["allowlist_extended"], false);
    assert_eq!(routes["proposed_amendment_authorizes_fetch"], false);
    assert_eq!(routes["network_requests_this_task"], 0);
    for route in routes["routes"].as_array().unwrap() {
        assert_eq!(route["fetched_this_task"], false);
        if route["class"] == "SAME_URL_REPEAT" || route["class"] == "FORBIDDEN_ENDPOINT" {
            assert_eq!(route["acceptable_independent_copy"], false);
        }
    }

    let corroboration = read_json(&plan.join("TRD-ARCH-03B5.2-claim-scenario-corroboration.json"));
    assert_eq!(
        corroboration["document_role"],
        "NON_RUNTIME_NON_WIRE_CORROBORATION_REGISTER"
    );
    assert_eq!(corroboration["claim_count"], 27);
    assert_eq!(corroboration["scenario_count"], 43);
    assert_eq!(corroboration["documented_claim_count"], 13);
    assert_eq!(corroboration["hypothesis_claim_count"], 14);
    assert_eq!(corroboration["xc_01"], "OPEN");
    assert_eq!(corroboration["xc_08_ibkr"], "OPEN");
    assert_eq!(corroboration["xc_02_pred"], "OPEN");
    assert_eq!(corroboration["xc_03_matrix"], "OPEN");
    assert_eq!(corroboration["xc_04_remainder"], "OPEN");
    assert_eq!(corroboration["live_trading_authorized"], false);
    let claims = corroboration["claims"].as_array().unwrap();
    assert_eq!(claims.len(), 27);
    let mut claim_ids = BTreeSet::new();
    for claim in claims {
        let id = claim["id"].as_str().unwrap();
        assert!(claim_ids.insert(id.to_string()));
        assert_eq!(claim["evidence"], "EXTERNAL_EVIDENCE_PENDING");
        assert_eq!(claim["execution"], "NOT_EXECUTED");
        assert_eq!(claim["empirical_upgrade"], false);
        assert_eq!(claim["pair_result"], "SECOND_COPY_PENDING");
        assert_eq!(claim["second_copy_corroborates_broker_behavior"], false);
        assert_eq!(claim["quotation_copied"], false);
        let status = claim["hypothesis_status"].as_str().unwrap();
        assert!(status == "DOCUMENTED_CLAIM_NOT_EMPIRICALLY_VERIFIED" || status == "HYPOTHESIS");
    }
    assert_eq!(claim_ids.len(), 27);
    for number in 1..=27 {
        assert!(claim_ids.contains(&format!("IBKR-CLM-{number:02}")));
    }
    let scenarios = corroboration["scenarios"].as_array().unwrap();
    assert_eq!(scenarios.len(), 43);
    let mut scenario_ids = BTreeSet::new();
    for scenario in scenarios {
        let id = scenario["id"].as_str().unwrap();
        assert!(scenario_ids.insert(id.to_string()));
        assert_eq!(scenario["evidence"], "EXTERNAL_EVIDENCE_PENDING");
        assert_eq!(scenario["execution"], "NOT_EXECUTED");
        assert_eq!(scenario["pair_result"], "SECOND_COPY_PENDING");
    }
    for (prefix, count) in [("A", 14), ("B", 11), ("C", 12), ("D", 6)] {
        for number in 1..=count {
            assert!(scenario_ids.contains(&format!("IBKR-SCN-{prefix}{number:02}")));
        }
    }
    assert_eq!(scenario_ids.len(), 43);

    let predecessor = read_json(&plan.join("TRD-ARCH-03B5.1-research-register.json"));
    let reads = predecessor["read_candidates"].as_array().unwrap();
    assert_eq!(reads.len(), 12);
    assert!(reads.iter().all(|read| read["approved"] == false));

    let metadata = read_json(&plan.join("TRD-ARCH-03B5.2-archive-metadata-manifest.json"));
    assert_eq!(
        metadata["document_role"],
        "NON_RUNTIME_NON_WIRE_ARCHIVE_METADATA_MANIFEST"
    );
    assert_eq!(metadata["byte_integrity_pass_without_bodies"], false);
    assert_eq!(
        metadata["absent_archive_status"],
        "ARCHIVED_BYTES_NOT_AVAILABLE"
    );
    assert_eq!(
        metadata["metadata_status_without_bodies"],
        "MANIFEST_METADATA_VALIDATED"
    );
    assert_eq!(metadata["local_package_is_remote_backup"], false);
    assert_eq!(metadata["encryption_applied"], false);
    assert_eq!(metadata["broker_raw_payloads_included"], false);
    assert_eq!(metadata["retention_duration"], "UNRECORDED");
    assert_eq!(metadata["custodian"], "UNRECORDED");
    let entries = metadata["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 29);
    let bodies = root.join("research-archive/ibkr-public-docs/bodies");
    if bodies.is_dir() {
        for entry in entries {
            let relative = entry["relative_path"].as_str().unwrap();
            let name = relative
                .strip_prefix("bodies/")
                .unwrap_or_else(|| panic!("pack path {relative}"));
            assert!(!name.contains('/') && !name.contains(".."));
            let bytes = read_bytes(&bodies.join(name));
            assert_eq!(
                bytes.len() as u64,
                entry["bytes"].as_u64().unwrap(),
                "{name}"
            );
            assert_eq!(
                sha256_hex(&bytes),
                entry["sha256"].as_str().unwrap(),
                "{name}"
            );
        }
    }
    let package = root.join(metadata["local_package_relative_path"].as_str().unwrap());
    if package.is_file() {
        let bytes = read_bytes(&package);
        assert_eq!(
            sha256_hex(&bytes),
            metadata["local_package_sha256"].as_str().unwrap()
        );
        assert_eq!(
            bytes.len() as u64,
            metadata["local_package_bytes"].as_u64().unwrap()
        );
    }

    let tool =
        String::from_utf8(read_bytes(&root.join("tools/research/archive_custody.py"))).unwrap();
    for line in tool.lines() {
        if line.starts_with("import ") || line.starts_with("from ") {
            assert!(!line.contains("urllib") && !line.contains("socket") && !line.contains("http"));
        }
    }
    let gitignore = String::from_utf8(read_bytes(&root.join(".gitignore"))).unwrap();
    assert!(gitignore.contains("/research-archive/"));
    assert!(gitignore.contains("*.ibkr-custody-pack.zip"));
    let registry =
        String::from_utf8(read_bytes(&root.join("contracts/registry/registry.json"))).unwrap();
    assert!(!registry.contains("TRD-ARCH-03B5.2"));
    let protocol = String::from_utf8(read_bytes(
        &plan.join("TRD-ARCH-03B4-ibkr-verification-protocol.md"),
    ))
    .unwrap();
    assert!(protocol.contains("| E0 |"));
    assert!(protocol.contains("| STOP | `NOT_AUTHORIZED` |"));
    for (relative, expected_hash, expected_len) in PROTECTED {
        let bytes = read_bytes(&root.join(relative));
        assert_eq!(bytes.len() as u64, *expected_len, "{relative}");
        assert_eq!(sha256_hex(&bytes), *expected_hash, "{relative}");
    }
    let adfr = read_json(&root.join("contracts/sources/ADFR-Consolidated-v1.0.json"));
    let adfr_entries = adfr["entries"].as_array().unwrap();
    assert_eq!(adfr_entries.len(), 78);
    assert!(
        adfr_entries
            .iter()
            .all(|entry| entry["verification"] == "NOT_VERIFIED")
    );
    let registry_json = read_json(&root.join("contracts/registry/registry.json"));
    assert_eq!(registry_json["registry_status"], "SKELETON_NOT_CANONICAL");
    assert_eq!(registry_json["part_b"], "NO-GO");
    assert_eq!(registry_json["live_trading_authorized"], false);
    assert_eq!(
        registry_json["broker_uniqueness_evidence"],
        "EVIDENCE_PENDING"
    );
}
