//! Documentation checks for TRD-ARCH-03B.5.3 source-independence adjudication.
//!
//! A passing check is not an IBKR verification, not a broker read, and not a
//! pair under ARCH-DEC-49. Metadata can validate when the ignored archive is
//! absent. That result is `ARCHIVED_BYTES_NOT_AVAILABLE`.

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

const FROZEN_ADJUDICATION_SHA256: &str =
    "802d5a38b7ab3d1689d006014221bd0f260550e5e91df8313b43b16a9f210fe7";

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
        "docs/architecture/TRD-ARCH-03B.5.2-report.md",
        "bf36fbd46005dc010a7cd9481a572476fe5973328db74c7faa48ab662f84ade1",
        17252,
    ),
];

fn verified_pair_defects(row: &Value) -> Vec<&'static str> {
    let mut defects = Vec::new();
    if row["pair_status"] != "VERIFIED_PAIR" {
        return defects;
    }
    let digest = row["candidate_sha256"].as_str().unwrap_or("");
    if digest.len() != 64 || !digest.chars().all(|ch| ch.is_ascii_hexdigit()) {
        defects.push("missing_candidate_sha256");
    }
    if row["candidate_documentation_bytes_retrieved"] != true {
        defects.push("missing_second_archive");
    }
    if row["version_equivalence"] != "PASS" {
        defects.push("missing_version_equivalence");
    }
    let mapping = row["version_mapping"].as_str().unwrap_or("");
    if mapping.is_empty() || mapping == "UNRECORDED" {
        defects.push("missing_version_mapping");
    }
    if row["official_authenticity"] != "PASS" {
        defects.push("authenticity_not_pass");
    }
    if row["independence_assessment"] != "PASS" {
        defects.push("independence_not_pass");
    }
    if row["wording_unambiguous"] != true {
        defects.push("wording_not_unambiguous");
    }
    let forbidden = [
        "SAME_URL_REPEAT",
        "SAME_ORIGIN_ALTERNATE_FORMAT",
        "CONTENT_NEGOTIATION_ALIAS",
        "THIRD_PARTY_MIRROR",
        "UNVERIFIED_GITHUB_OWNER",
        "MISSING_VERSION_MAPPING",
        "MISSING_SECOND_ARCHIVE",
        "OUT_OF_SCOPE_REDIRECT",
        "UPSTREAM_SOURCE_WITHOUT_POLICY",
    ];
    if forbidden.contains(&row["candidate_class"].as_str().unwrap_or("")) {
        defects.push("forbidden_class");
    }
    if row["primary_url"] == row["candidate_url"] {
        defects.push("same_url_repeat");
    }
    defects
}

#[test]
fn independence_adjudication_does_not_invent_a_verified_pair() {
    let root = repo_root();
    let plan = root.join("contracts/verification-plans");
    let adjudication = read_bytes(&plan.join("TRD-ARCH-03B5.3-independence-adjudication.md"));
    assert_eq!(sha256_hex(&adjudication), FROZEN_ADJUDICATION_SHA256);
    let adjudication_text = String::from_utf8(adjudication).expect("adjudication utf-8");
    assert!(adjudication_text.contains("INDEPENDENCE_ADJUDICATION_PENDING"));
    assert!(adjudication_text.contains("NORM-MD-V1"));
    assert!(adjudication_text.contains("does not ratify"));
    assert!(!adjudication_text.contains("## ARCH-DEC-63"));

    let auth = String::from_utf8(read_bytes(
        &plan.join("TRD-ARCH-03B5.3-limited-e0-authorization.md"),
    ))
    .expect("authorization utf-8");
    assert!(auth.contains("2026-11-22"));
    assert!(auth.contains("E1 offline fixtures and replay | STOP"));
    assert!(auth.contains("E2 broker reads | STOP"));
    assert!(auth.contains("E3 broker fault injection and order experiments | STOP"));
    assert!(auth.contains("E4 adjudication and ratification | STOP"));
    assert!(auth.contains("not a design-policy ratification"));
    assert!(!auth.contains("## ARCH-DEC-63"));

    let pairs = read_json(&plan.join("TRD-ARCH-03B5.3-pair-evaluation.json"));
    assert_eq!(
        pairs["document_role"],
        "NON_RUNTIME_NON_WIRE_PAIR_EVALUATION"
    );
    assert_eq!(pairs["pair_count"], 29);
    assert_eq!(pairs["verified_pair_count"], 0);
    assert_eq!(pairs["arch_dec_49_satisfied"], false);
    assert_eq!(pairs["external_broker_tests_executed"], false);
    assert_eq!(pairs["reads_approved"], "NO_READS_APPROVED");
    assert_eq!(pairs["live_trading_authorized"], false);
    assert_eq!(pairs["arch_dec_63_assigned"], false);
    assert_eq!(pairs["new_arch_dec_assigned"], false);
    assert_eq!(pairs["closes_xc_findings"], false);
    assert_eq!(
        pairs["independence_policy"],
        "INDEPENDENCE_ADJUDICATION_PENDING"
    );
    for stage in ["stage_e1", "stage_e2", "stage_e3", "stage_e4"] {
        assert_eq!(pairs[stage], "STOP");
    }
    let rows = pairs["pairs"].as_array().expect("pairs");
    assert_eq!(rows.len(), 29);
    let mut ids = BTreeSet::new();
    for row in rows {
        let id = row["primary_source_id"].as_str().unwrap();
        assert!(ids.insert(id.to_string()), "duplicate {id}");
        assert_eq!(row["pair_status"], "SECOND_COPY_PENDING");
        assert_eq!(row["primary_version"], "UNRECORDED");
        assert!(row["candidate_sha256"].is_null());
        assert_eq!(row["candidate_documentation_bytes_retrieved"], false);
        assert_ne!(row["version_equivalence"], "PASS");
        assert_eq!(row["primary_sha256"].as_str().unwrap().len(), 64);
        assert!(verified_pair_defects(row).is_empty());
        let url = row["primary_url"].as_str().unwrap();
        assert!(url.starts_with("https://www.interactivebrokers.com/docs"));
    }
    assert_eq!(ids.len(), 29);
    for number in 1..=29 {
        assert!(ids.contains(&format!("SRC-03B51-{number:03}")));
    }
    let order = rows
        .iter()
        .find(|row| row["primary_source_id"] == "SRC-03B51-008")
        .expect("order id row");
    let rejected = order["rejected_candidates"].as_array().unwrap();
    assert!(rejected.len() >= 2);
    assert!(
        rejected
            .iter()
            .any(|item| item["class"] == "SAME_URL_REPEAT"
                && item["acceptable_independent_copy"] == false)
    );
    assert!(rejected.iter().any(|item| {
        item["class"] == "SAME_ORIGIN_ALTERNATE_FORMAT"
            && item["acceptable_independent_copy"] == false
    }));
    for case in pairs["negative_cases"].as_array().unwrap() {
        assert_ne!(case["pair_status"], "VERIFIED_PAIR");
        assert_eq!(case["acceptable_independent_copy"], false);
    }

    let same_url = serde_json::json!({
        "pair_status": "VERIFIED_PAIR",
        "primary_url": "https://www.interactivebrokers.com/docs/same",
        "candidate_url": "https://www.interactivebrokers.com/docs/same",
        "candidate_class": "SAME_URL_REPEAT",
        "candidate_sha256": null,
        "candidate_documentation_bytes_retrieved": false,
        "version_equivalence": "UNKNOWN",
        "version_mapping": "UNRECORDED",
        "official_authenticity": "UNKNOWN",
        "independence_assessment": "UNKNOWN",
        "wording_unambiguous": false
    });
    let defects = verified_pair_defects(&same_url);
    assert!(defects.contains(&"same_url_repeat"));
    assert!(defects.contains(&"missing_candidate_sha256"));
    assert!(defects.contains(&"missing_second_archive"));
    assert!(defects.contains(&"missing_version_mapping"));
    assert!(defects.contains(&"forbidden_class"));

    let retrieval = read_json(&plan.join("TRD-ARCH-03B5.3-retrieval-and-provenance.json"));
    assert_eq!(retrieval["source_bytes_obtained"], false);
    assert_eq!(retrieval["fetch_blocker"], "FETCH_BLOCKED_SCOPE");
    assert_eq!(retrieval["redirects_followed"], 0);
    assert_eq!(retrieval["external_broker_tests_executed"], false);
    assert_eq!(retrieval["official_source_ownership_proven"], false);
    assert_eq!(retrieval["adjudication_sha256"], FROZEN_ADJUDICATION_SHA256);
    let allowed = [
        "https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/landing-page/index.mdx?plain=1",
        "https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/tws-api/pages/doc/api-introduction.mdx?plain=1",
        "https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/web-api/pages/introduction/introduction.mdx?plain=1",
    ];
    let requests = retrieval["requests"].as_array().unwrap();
    assert_eq!(
        requests.len() as u64,
        retrieval["network_request_count"].as_u64().unwrap()
    );
    for request in requests {
        let url = request["requested_url"].as_str().unwrap();
        assert!(allowed.contains(&url), "{url}");
        assert_eq!(request["cookies_sent"], false);
        assert_eq!(request["redirects_followed"], 0);
        assert!(!url.contains("raw.githubusercontent.com"));
        assert!(!url.contains("api.github.com"));
    }
    let blocked = retrieval["hosts_not_requested"].as_array().unwrap();
    for host in [
        "raw.githubusercontent.com",
        "api.github.com",
        "codeload.github.com",
        "objects.githubusercontent.com",
    ] {
        assert!(blocked.iter().any(|item| item == host), "{host}");
    }

    let corroboration = read_json(&plan.join("TRD-ARCH-03B5.2-claim-scenario-corroboration.json"));
    assert_eq!(corroboration["claim_count"], 27);
    assert_eq!(corroboration["scenario_count"], 43);
    let claims = corroboration["claims"].as_array().unwrap();
    assert_eq!(claims.len(), 27);
    assert!(claims.iter().all(|claim| {
        claim["evidence"] == "EXTERNAL_EVIDENCE_PENDING"
            && claim["execution"] == "NOT_EXECUTED"
            && claim["empirical_upgrade"] == false
    }));
    let scenarios = corroboration["scenarios"].as_array().unwrap();
    assert_eq!(scenarios.len(), 43);
    assert!(scenarios.iter().all(|scenario| {
        scenario["evidence"] == "EXTERNAL_EVIDENCE_PENDING"
            && scenario["execution"] == "NOT_EXECUTED"
    }));

    let metadata = read_json(&plan.join("TRD-ARCH-03B5.2-archive-metadata-manifest.json"));
    assert_eq!(metadata["byte_integrity_pass_without_bodies"], false);
    assert_eq!(
        metadata["absent_archive_status"],
        "ARCHIVED_BYTES_NOT_AVAILABLE"
    );
    assert_eq!(metadata["entries"].as_array().unwrap().len(), 29);
    let bodies = root.join("research-archive/ibkr-public-docs/bodies");
    if !bodies.is_dir() {
        assert_ne!(
            metadata["absent_archive_status"],
            "ARCHIVED_BYTES_VALIDATED"
        );
    }
    let package = root.join(metadata["local_package_relative_path"].as_str().unwrap());
    if package.is_file() {
        let bytes = read_bytes(&package);
        assert_eq!(
            sha256_hex(&bytes),
            "c3c4cd65452c2c8f9224191acc91dc71733d6995cc71d83e3443743dd5e1a05e"
        );
    }

    let registry_text =
        String::from_utf8(read_bytes(&root.join("contracts/registry/registry.json"))).unwrap();
    assert!(!registry_text.contains("TRD-ARCH-03B5.3"));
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

    let report = String::from_utf8(read_bytes(
        &root.join("docs/architecture/TRD-ARCH-03B.5.3-report.md"),
    ))
    .expect("report utf-8");
    assert!(report.contains("VERDICT: PARTIAL"));
    assert!(report.contains("PUSHED: NO"));
    assert!(report.contains("A03B53-G06 | PARTIAL"));
    assert!(report.contains("external_broker_tests_executed=false"));
    assert!(report.contains("NO_READS_APPROVED"));
    assert!(!report.contains("external_broker_tests_executed=true"));
    assert!(!report.contains("live_trading_authorized=true"));
}
