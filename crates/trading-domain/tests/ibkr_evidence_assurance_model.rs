//! Documentation checks for the TRD-ARCH-03B.6 evidence-assurance draft.
//!
//! A passing check is not an IBKR verification, not a stage release, and not
//! satisfaction of ARCH-DEC-49. The predicate table is a fixture in this test.
//! It is not a production policy engine. No socket is opened by this test.
//! That fact does not prove the absence of every other network connection.

use std::collections::{BTreeMap, BTreeSet};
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
    let text = read_text(path);
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("json {}: {error}", path.display()))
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
        "contracts/verification-plans/TRD-ARCH-03B5.1-research-register.json",
        "593edb3b91b906c57e07f25f3ec4e8e6d85abb2dde36ee159c3946563aaab391",
        73636,
    ),
    (
        "contracts/verification-plans/TRD-ARCH-03B5.2-claim-scenario-corroboration.json",
        "77e895cf01d958eb62b5490a6ce95513622be84fa01e4a7ef09a71587a7ef765",
        47701,
    ),
    (
        "contracts/verification-plans/TRD-ARCH-03B5.3-independence-adjudication.md",
        "802d5a38b7ab3d1689d006014221bd0f260550e5e91df8313b43b16a9f210fe7",
        13581,
    ),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tri {
    True,
    False,
    Unknown,
}

fn required_predicates(purpose: &str) -> &'static [&'static str] {
    match purpose {
        "RESEARCH_REFERENCE" => &[
            "bytes_hash_verified",
            "labeled_non_ratifying",
            "scope_current",
            "no_blocking_conflict",
        ],
        "DOCUMENTARY_ASSERTION" => &[
            "bytes_hash_verified",
            "source_bound",
            "labeled_non_empirical",
            "scope_current",
            "no_blocking_conflict",
        ],
        "E0_COMPLETION" => &[
            "bytes_hash_verified",
            "version_pinned",
            "independent_acquisition_path",
            "scope_current",
            "no_blocking_conflict",
        ],
        "OFFLINE_FIXTURE_DESIGN" => &[
            "synthetic_not_external",
            "oracle_limits_recorded",
            "no_blocking_conflict",
        ],
        "EMPIRICAL_TEST_PLANNING" => &[
            "scenario_recorded",
            "oracle_limits_recorded",
            "explicitly_not_executed",
            "scope_current",
            "no_blocking_conflict",
        ],
        "CLAIM_RATIFICATION" => &[
            "bytes_hash_verified",
            "version_pinned",
            "independent_acquisition_path",
            "independent_authorship",
            "scope_current",
            "no_blocking_conflict",
            "separate_dated_authorization",
        ],
        "OPERATIONAL_AUTHORIZATION" => &["operational_release_permitted"],
        other => panic!("unknown purpose {other}"),
    }
}

fn policy_suitable(purpose: &str, predicates: &BTreeMap<&str, Tri>) -> bool {
    if purpose == "OPERATIONAL_AUTHORIZATION" {
        return false;
    }
    required_predicates(purpose)
        .iter()
        .all(|name| predicates.get(name).copied() == Some(Tri::True))
}

fn operational_authorization() -> bool {
    false
}

fn base_predicates() -> BTreeMap<&'static str, Tri> {
    BTreeMap::from([
        ("bytes_hash_verified", Tri::True),
        ("version_pinned", Tri::True),
        ("independent_acquisition_path", Tri::True),
        ("independent_authorship", Tri::True),
        ("scope_current", Tri::True),
        ("no_blocking_conflict", Tri::True),
        ("labeled_non_ratifying", Tri::True),
        ("labeled_non_empirical", Tri::True),
        ("source_bound", Tri::True),
        ("synthetic_not_external", Tri::True),
        ("oracle_limits_recorded", Tri::True),
        ("scenario_recorded", Tri::True),
        ("explicitly_not_executed", Tri::True),
        ("separate_dated_authorization", Tri::False),
        ("operational_release_permitted", Tri::False),
    ])
}

fn assert_not_operational(purpose: &str, predicates: &BTreeMap<&str, Tri>) {
    let suitable = policy_suitable(purpose, predicates);
    assert!(!operational_authorization());
    if suitable {
        assert_ne!(purpose, "OPERATIONAL_AUTHORIZATION");
    }
}

#[test]
fn negative_policy_fixtures_fail_closed_and_never_authorize() {
    let purposes = [
        "RESEARCH_REFERENCE",
        "DOCUMENTARY_ASSERTION",
        "E0_COMPLETION",
        "OFFLINE_FIXTURE_DESIGN",
        "EMPIRICAL_TEST_PLANNING",
        "CLAIM_RATIFICATION",
        "OPERATIONAL_AUTHORIZATION",
    ];

    let mut unknown = base_predicates();
    unknown.insert("bytes_hash_verified", Tri::Unknown);
    assert!(!policy_suitable("RESEARCH_REFERENCE", &unknown));
    assert!(!policy_suitable("E0_COMPLETION", &unknown));

    let mut conflict = base_predicates();
    conflict.insert("no_blocking_conflict", Tri::False);
    for purpose in purposes {
        if required_predicates(purpose).contains(&"no_blocking_conflict") {
            assert!(!policy_suitable(purpose, &conflict), "{purpose}");
        }
        assert_not_operational(purpose, &conflict);
    }

    let mut same_url = base_predicates();
    same_url.insert("independent_acquisition_path", Tri::False);
    assert!(!policy_suitable("E0_COMPLETION", &same_url));
    assert!(!policy_suitable("CLAIM_RATIFICATION", &same_url));

    let mut same_author = base_predicates();
    same_author.insert("independent_acquisition_path", Tri::Unknown);
    same_author.insert("independent_authorship", Tri::False);
    assert!(!policy_suitable("E0_COMPLETION", &same_author));
    assert!(!policy_suitable("CLAIM_RATIFICATION", &same_author));
    assert!(policy_suitable("RESEARCH_REFERENCE", &same_author));
    assert!(!operational_authorization());

    let mut unbound = base_predicates();
    unbound.insert("version_pinned", Tri::Unknown);
    assert!(!policy_suitable("E0_COMPLETION", &unbound));
    assert!(policy_suitable("RESEARCH_REFERENCE", &unbound));
    assert!(!operational_authorization());

    let mut missing_bytes = base_predicates();
    missing_bytes.insert("bytes_hash_verified", Tri::False);
    assert!(!policy_suitable("RESEARCH_REFERENCE", &missing_bytes));
    assert!(!policy_suitable("DOCUMENTARY_ASSERTION", &missing_bytes));
    assert!(!policy_suitable("E0_COMPLETION", &missing_bytes));

    let mut scope_change = base_predicates();
    scope_change.insert("scope_current", Tri::False);
    assert!(!policy_suitable("RESEARCH_REFERENCE", &scope_change));
    assert!(!policy_suitable("DOCUMENTARY_ASSERTION", &scope_change));
    assert!(!policy_suitable("E0_COMPLETION", &scope_change));
    assert!(!policy_suitable("EMPIRICAL_TEST_PLANNING", &scope_change));

    let mut missing_auth = base_predicates();
    missing_auth.insert("separate_dated_authorization", Tri::False);
    assert!(policy_suitable("E0_COMPLETION", &missing_auth));
    assert!(!policy_suitable("CLAIM_RATIFICATION", &missing_auth));
    assert!(!policy_suitable("OPERATIONAL_AUTHORIZATION", &missing_auth));
    assert!(!operational_authorization());

    let mut complete = base_predicates();
    complete.insert("separate_dated_authorization", Tri::True);
    complete.insert("operational_release_permitted", Tri::True);
    assert!(policy_suitable("RESEARCH_REFERENCE", &complete));
    assert!(policy_suitable("E0_COMPLETION", &complete));
    assert!(policy_suitable("CLAIM_RATIFICATION", &complete));
    assert!(!policy_suitable("OPERATIONAL_AUTHORIZATION", &complete));
    assert!(!operational_authorization());
    for purpose in purposes {
        assert_not_operational(purpose, &complete);
    }
}

#[test]
fn draft_traceability_does_not_upgrade_historical_status() {
    let root = repo_root();
    let plan = root.join("contracts/verification-plans");
    let draft = read_json(&plan.join("TRD-ARCH-03B6-draft-traceability.json"));
    assert_eq!(
        draft["document_role"],
        "NON_RUNTIME_NON_WIRE_DRAFT_TRACEABILITY"
    );
    assert_eq!(draft["status"], "DRAFT_NOT_RATIFIED");
    assert_eq!(draft["not_a_canonical_type"], true);
    assert_eq!(draft["not_a_schema"], true);
    assert_eq!(draft["supersession_decided"], false);
    assert_eq!(draft["arch_dec_49_satisfied"], false);
    assert_eq!(draft["arch_dec_63_assigned"], false);
    assert_eq!(draft["new_arch_dec_assigned"], false);
    assert_eq!(draft["ibkrsrcq_01"], "USER_SELECTED_FOR_DESIGN_ONLY");
    assert_eq!(draft["ibkrsrcq_01_variant"], "C");
    assert_eq!(draft["ibkrsrcq_01_variants_a_and_b"], "NOT_ESTABLISHED");
    assert_eq!(draft["eamq_status"], "USER_DECISION_PENDING");
    assert_eq!(draft["numeric_score"], false);
    assert_eq!(draft["compensation_across_dimensions"], false);
    assert_eq!(draft["live_trading_authorized"], false);
    assert_eq!(draft["reads_approved"], "NO_READS_APPROVED");
    assert_eq!(draft["external_broker_tests_executed"], false);
    assert_eq!(draft["network_requests_this_task"], 0);
    assert_eq!(draft["head_timestamp_backfilled"], false);
    assert_eq!(draft["verified_pair_count"], 0);
    assert_eq!(draft["primary_count"], 29);
    assert_eq!(draft["claim_count"], 27);
    assert_eq!(draft["scenario_count"], 43);
    assert_eq!(draft["documented_claim_count"], 13);
    for stage in [
        "stage_e0_protocol",
        "stage_e1",
        "stage_e2",
        "stage_e3",
        "stage_e4",
    ] {
        assert_eq!(draft[stage], "STOP");
    }
    for finding in [
        "xc_01",
        "xc_08_ibkr",
        "xc_02_pred",
        "xc_03_matrix",
        "xc_04_operational_remainder",
    ] {
        assert_eq!(draft[finding], "OPEN");
    }
    let questions = draft["eamq_ids"].as_array().expect("questions");
    assert_eq!(questions.len(), 12);
    for number in 1..=12 {
        assert_eq!(
            questions[number - 1].as_str().unwrap(),
            format!("EAMQ-{number:02}")
        );
    }

    let primaries = draft["primaries"].as_array().expect("primaries");
    assert_eq!(primaries.len(), 29);
    let mut primary_ids = BTreeSet::new();
    for row in primaries {
        let id = row["id"].as_str().unwrap();
        assert!(primary_ids.insert(id.to_string()), "duplicate {id}");
        assert_eq!(row["draft_A"], "UNKNOWN");
        assert_ne!(row["draft_A"], "ESTABLISHED");
        assert_eq!(row["draft_V"], "UNKNOWN");
        assert_eq!(row["historical_pair_status"], "SECOND_COPY_PENDING");
        assert_eq!(row["historical_document_version"], "UNRECORDED");
        assert_eq!(row["pair_level"]["draft_D"], "NONE");
        assert_ne!(row["pair_level"]["draft_D"], "INDEPENDENT_PATH");
        assert!(row["pair_level"]["candidate_sha256"].is_null());
        assert_eq!(row["pair_level"]["arch_dec_49_satisfied"], false);
        assert_eq!(row["e0_completion"], "NOT_SUITABLE");
        assert_eq!(row["operational_authorization"], "NOT_AUTHORIZED");
        assert_eq!(row["claim_level_not_transferred"], true);
        assert_eq!(row["observation_level_not_transferred"], true);
        assert_eq!(row["authorization"], "NOT_AUTHORIZED");
        assert_eq!(row["review_status"], "NOT_A_DECISION");
        assert_eq!(
            row["research_reference_this_worktree"],
            "POLICY_SUITABLE_NOT_AUTHORIZATION"
        );
        assert_ne!(
            row["research_reference_this_worktree"],
            row["operational_authorization"]
        );
        let digest = row["sha256"].as_str().unwrap();
        assert_eq!(digest.len(), 64);
    }
    assert_eq!(primary_ids.len(), 29);
    for number in 1..=29 {
        assert!(primary_ids.contains(&format!("SRC-03B51-{number:03}")));
    }
    let order = primaries
        .iter()
        .find(|row| row["id"] == "SRC-03B51-008")
        .expect("order id primary");
    let rejected = order["pair_level"]["rejected_relationships"]
        .as_array()
        .expect("rejected");
    assert!(
        rejected
            .iter()
            .any(|item| item["class"] == "SAME_URL_REPEAT"
                && item["draft_D"] == "REJECTED"
                && item["acceptable_independent_copy"] == false)
    );
    assert!(rejected.iter().any(
        |item| item["class"] == "SAME_ORIGIN_ALTERNATE_FORMAT" && item["draft_D"] == "REJECTED"
    ));
    for id in ["SRC-03B51-001", "SRC-03B51-003", "SRC-03B51-004"] {
        let row = primaries.iter().find(|item| item["id"] == id).unwrap();
        assert_eq!(row["pair_level"]["candidate_class"], "EDIT_LINK_HTTP_404");
        assert_eq!(row["pair_level"]["candidate_I"], "BYTES_UNAVAILABLE");
        assert!(row["pair_level"]["candidate_sha256"].is_null());
    }

    let corroboration = read_json(&plan.join("TRD-ARCH-03B5.2-claim-scenario-corroboration.json"));
    let claims = draft["claims"].as_array().expect("claims");
    assert_eq!(claims.len(), 27);
    let mut claim_ids = BTreeSet::new();
    let mut documented = 0;
    for (draft_row, historical) in claims
        .iter()
        .zip(corroboration["claims"].as_array().unwrap())
    {
        let id = draft_row["id"].as_str().unwrap();
        assert_eq!(id, historical["id"].as_str().unwrap());
        assert!(claim_ids.insert(id.to_string()));
        assert_eq!(
            draft_row["historical_evidence"],
            "EXTERNAL_EVIDENCE_PENDING"
        );
        assert_eq!(draft_row["historical_execution"], "NOT_EXECUTED");
        assert_eq!(historical["evidence"], "EXTERNAL_EVIDENCE_PENDING");
        assert_eq!(historical["execution"], "NOT_EXECUTED");
        assert_eq!(draft_row["empirical_upgrade"], false);
        assert_eq!(draft_row["draft_B"], "NOT_EXECUTED");
        assert_eq!(draft_row["e0_completion"], "NOT_SUITABLE");
        assert_eq!(draft_row["claim_ratification"], "NOT_SUITABLE");
        assert_eq!(draft_row["operational_authorization"], "NOT_AUTHORIZED");
        assert_eq!(draft_row["artifact_dimensions_not_transferred"], true);
        let status = draft_row["historical_hypothesis_status"].as_str().unwrap();
        assert_eq!(status, historical["hypothesis_status"].as_str().unwrap());
        if status == "DOCUMENTED_CLAIM_NOT_EMPIRICALLY_VERIFIED" {
            documented += 1;
            assert_eq!(draft_row["draft_C"], "SINGLE_SOURCE");
        } else {
            assert_eq!(status, "HYPOTHESIS");
            assert_eq!(draft_row["draft_C"], "UNKNOWN");
            assert_eq!(draft_row["documentary_assertion"], "NOT_SUITABLE");
        }
        if draft_row["conflict_status"] == "UNRESOLVED_DOCUMENTATION_CONFLICT" {
            assert_eq!(draft_row["documentary_assertion"], "NOT_SUITABLE");
        }
        assert_ne!(draft_row["draft_C"], "INDEPENDENT_AUTHOR_CORROBORATED");
        assert_ne!(draft_row["draft_B"], "VERIFIED_WITHIN_SCOPE");
    }
    assert_eq!(documented, 13);
    assert_eq!(claim_ids.len(), 27);
    for number in 1..=27 {
        assert!(claim_ids.contains(&format!("IBKR-CLM-{number:02}")));
    }
    for id in ["IBKR-CLM-01", "IBKR-CLM-04", "IBKR-CLM-11"] {
        let row = claims.iter().find(|item| item["id"] == id).unwrap();
        assert_eq!(row["conflict_status"], "UNRESOLVED_DOCUMENTATION_CONFLICT");
        assert_eq!(row["documentary_assertion"], "NOT_SUITABLE");
    }

    let scenarios = draft["scenarios"].as_array().expect("scenarios");
    assert_eq!(scenarios.len(), 43);
    let mut scenario_ids = BTreeSet::new();
    for (draft_row, historical) in scenarios
        .iter()
        .zip(corroboration["scenarios"].as_array().unwrap())
    {
        let id = draft_row["id"].as_str().unwrap();
        assert_eq!(id, historical["id"].as_str().unwrap());
        assert!(scenario_ids.insert(id.to_string()));
        assert_eq!(
            draft_row["historical_evidence"],
            "EXTERNAL_EVIDENCE_PENDING"
        );
        assert_eq!(draft_row["historical_execution"], "NOT_EXECUTED");
        assert_eq!(draft_row["draft_B"], "NOT_EXECUTED");
        assert_eq!(draft_row["empirical_upgrade"], false);
        assert_eq!(draft_row["draft_C_not_transferred_from_claims"], true);
        assert_eq!(draft_row["empirical_result"], "NOT_SUITABLE");
        assert_eq!(draft_row["operational_authorization"], "NOT_AUTHORIZED");
        assert_eq!(
            draft_row["historical_hypothesis_status"],
            historical["hypothesis_status"]
        );
    }
    assert_eq!(scenario_ids.len(), 43);
    let expected_scenarios = [
        "IBKR-SCN-A01",
        "IBKR-SCN-A02",
        "IBKR-SCN-A03",
        "IBKR-SCN-A04",
        "IBKR-SCN-A05",
        "IBKR-SCN-A06",
        "IBKR-SCN-A07",
        "IBKR-SCN-A08",
        "IBKR-SCN-A09",
        "IBKR-SCN-A10",
        "IBKR-SCN-A11",
        "IBKR-SCN-A12",
        "IBKR-SCN-A13",
        "IBKR-SCN-A14",
        "IBKR-SCN-B01",
        "IBKR-SCN-B02",
        "IBKR-SCN-B03",
        "IBKR-SCN-B04",
        "IBKR-SCN-B05",
        "IBKR-SCN-B06",
        "IBKR-SCN-B07",
        "IBKR-SCN-B08",
        "IBKR-SCN-B09",
        "IBKR-SCN-B10",
        "IBKR-SCN-B11",
        "IBKR-SCN-C01",
        "IBKR-SCN-C02",
        "IBKR-SCN-C03",
        "IBKR-SCN-C04",
        "IBKR-SCN-C05",
        "IBKR-SCN-C06",
        "IBKR-SCN-C07",
        "IBKR-SCN-C08",
        "IBKR-SCN-C09",
        "IBKR-SCN-C10",
        "IBKR-SCN-C11",
        "IBKR-SCN-C12",
        "IBKR-SCN-D01",
        "IBKR-SCN-D02",
        "IBKR-SCN-D03",
        "IBKR-SCN-D04",
        "IBKR-SCN-D05",
        "IBKR-SCN-D06",
    ];
    for id in expected_scenarios {
        assert!(scenario_ids.contains(id), "{id}");
    }

    let archive = &draft["worktree_archive"];
    assert!(
        archive["integrity_note"]
            .as_str()
            .unwrap()
            .contains("ARCHIVED_BYTES_NOT_AVAILABLE")
    );
    assert_eq!(
        archive["package_sha256"],
        "c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e"
    );
    assert_eq!(
        archive["publisher_evidence_is_not_draft_A_established"],
        true
    );
    let package = root.join(archive["package_relative_path"].as_str().unwrap());
    if package.is_file() {
        let bytes = read_bytes(&package);
        assert_eq!(
            bytes.len() as u64,
            archive["package_bytes"].as_u64().unwrap()
        );
        assert_eq!(
            sha256_hex(&bytes),
            archive["package_sha256"].as_str().unwrap()
        );
    } else {
        assert_ne!(archive["integrity_note"], "ARCHIVED_BYTES_VALIDATED");
    }

    for source in draft["consulted_sources"].as_array().unwrap() {
        let relative = source["path"].as_str().unwrap();
        let bytes = read_bytes(&root.join(relative));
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
    for (relative, expected_hash, expected_len) in PROTECTED {
        let bytes = read_bytes(&root.join(relative));
        assert_eq!(bytes.len() as u64, *expected_len, "{relative}");
        assert_eq!(sha256_hex(&bytes), *expected_hash, "{relative}");
    }

    let registry = read_json(&root.join("contracts/registry/registry.json"));
    assert_eq!(registry["registry_status"], "SKELETON_NOT_CANONICAL");
    assert_eq!(registry["part_b"], "NO-GO");
    assert_eq!(registry["live_trading_authorized"], false);
    assert_eq!(registry["broker_uniqueness_evidence"], "EVIDENCE_PENDING");
    let registry_text = read_text(&root.join("contracts/registry/registry.json"));
    assert!(!registry_text.contains("TRD-ARCH-03B6"));
    let adfr = read_json(&root.join("contracts/sources/ADFR-Consolidated-v1.0.json"));
    let entries = adfr["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 78);
    assert!(
        entries
            .iter()
            .all(|entry| entry["verification"] == "NOT_VERIFIED")
    );
    let successor = entries
        .iter()
        .find(|entry| entry["id"] == "ADFR-CR-B10-001")
        .unwrap();
    let predecessor = entries
        .iter()
        .find(|entry| entry["id"] == "ADFR-CROSS-005")
        .unwrap();
    assert_eq!(successor["supersedes"], "ADFR-CROSS-005");
    assert_eq!(successor["verification"], "NOT_VERIFIED");
    assert_eq!(predecessor["superseded_by"], "ADFR-CR-B10-001");
    assert_eq!(predecessor["lifecycle"], "SUPERSEDED");
    assert_eq!(predecessor["verification"], "NOT_VERIFIED");
    assert_eq!(predecessor["status"], "PROPOSED_FOR_ACCEPTANCE");

    let model = read_text(&plan.join("TRD-ARCH-03B6-evidence-assurance-model.md"));
    assert!(model.contains("E = (A, I, V, D, C, B)"));
    assert!(model.contains("POLICY_SUITABLE_NOT_AUTHORIZATION"));
    assert!(model.contains("unknown_required_predicate"));
    assert!(model.contains("contradictory_evidence"));
    assert!(model.contains("same_url_repeat"));
    assert!(model.contains("same_authorship"));
    assert!(model.contains("unbound_version"));
    assert!(model.contains("missing_bytes"));
    assert!(model.contains("scope_change"));
    assert!(model.contains("missing_separate_authorization"));
    assert!(model.contains("No socket is opened by the documentation test."));
    assert!(!model.contains("## ARCH-DEC-63"));
    assert!(model.contains("No supersession is decided."));

    let matrix = read_text(&plan.join("TRD-ARCH-03B6-policy-matrix.md"));
    assert!(matrix.contains("RESEARCH_REFERENCE"));
    assert!(matrix.contains("DOCUMENTARY_ASSERTION"));
    assert!(matrix.contains("E0_COMPLETION"));
    assert!(matrix.contains("OFFLINE_FIXTURE_DESIGN"));
    assert!(matrix.contains("EMPIRICAL_TEST_PLANNING"));
    assert!(matrix.contains("CLAIM_RATIFICATION"));
    assert!(matrix.contains("OPERATIONAL_AUTHORIZATION"));
    assert!(matrix.contains("Unpaired sources are insufficient"));
    assert!(!matrix.contains("## ARCH-DEC-63"));

    let review = read_text(&plan.join("TRD-ARCH-03B6-source-policy-conflict-review.md"));
    assert!(review.contains("INDEPENDENCE_ADJUDICATION_PENDING"));
    assert!(review.contains("REQUIRES_EXPLICIT_SUPERSESSION"));
    assert!(review.contains("No supersession is decided."));
    assert!(review.contains("USER_SELECTED_FOR_DESIGN_ONLY"));
    assert!(!review.contains("## ARCH-DEC-63"));
    assert!(!review.contains("ARCH-DEC-49 is superseded"));

    let approval = read_text(&plan.join("TRD-ARCH-03B6-approval-requests.md"));
    assert_eq!(
        approval
            .matches("**Status:** `USER_DECISION_PENDING`.")
            .count(),
        12
    );
    assert_eq!(
        approval
            .matches("**Recommendation (not a selection):**")
            .count(),
        12
    );
    assert!(approval.contains("USER_SELECTED_FOR_DESIGN_ONLY"));
    assert!(approval.contains("REQUIRES_EXPLICIT_SUPERSESSION"));
    assert!(approval.contains("CONFLICTS_WITH_BINDING_POLICY"));
    assert!(approval.contains("No supersession is decided."));
    assert!(!approval.contains("## ARCH-DEC-63"));
    for number in 1..=12 {
        assert!(approval.contains(&format!("## EAMQ-{number:02}")));
        assert!(approval.contains("**Alternative A"));
        assert!(approval.contains("**Alternative B"));
        assert!(approval.contains("**Alternative C"));
    }
}
