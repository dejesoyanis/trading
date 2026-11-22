#!/usr/bin/env python3
"""Pure checks for TRD-ARCH-03B.5.3 pair labels.

This module does not read the network and does not decide ARCH-DEC-49.
`VERIFIED_PAIR` is refused unless every required fact is present. A missing
fact is a defect, not a pass.
"""

from __future__ import annotations

import re

SHA256_HEX = re.compile(r"[0-9a-f]{64}\Z")
FORBIDDEN_CLASSES = frozenset(
    {
        "SAME_URL_REPEAT",
        "SAME_ORIGIN_ALTERNATE_FORMAT",
        "CONTENT_NEGOTIATION_ALIAS",
        "THIRD_PARTY_MIRROR",
        "UNVERIFIED_GITHUB_OWNER",
        "MISSING_VERSION_MAPPING",
        "MISSING_SECOND_ARCHIVE",
        "OUT_OF_SCOPE_REDIRECT",
        "UPSTREAM_SOURCE_WITHOUT_POLICY",
    }
)
ALLOWED_PAIR_STATUS = frozenset(
    {
        "VERIFIED_PAIR",
        "SECOND_COPY_PENDING",
        "REJECTED",
        "INDEPENDENCE_ADJUDICATION_PENDING",
    }
)


def verified_pair_defects(row: dict) -> list[str]:
    """Return why a row must not be called `VERIFIED_PAIR`.

    An empty list means this function does not object. It is not a
    ratification and it is not broker evidence.
    """
    if not isinstance(row, dict):
        return ["row_not_object"]
    status = row.get("pair_status")
    if status not in ALLOWED_PAIR_STATUS:
        return ["bad_pair_status"]
    if status != "VERIFIED_PAIR":
        return []
    defects: list[str] = []
    digest = row.get("candidate_sha256")
    if not isinstance(digest, str) or SHA256_HEX.fullmatch(digest) is None:
        defects.append("missing_candidate_sha256")
    if row.get("candidate_documentation_bytes_retrieved") is not True:
        defects.append("missing_second_archive")
    if row.get("version_equivalence") != "PASS":
        defects.append("missing_version_equivalence")
    mapping = row.get("version_mapping")
    if not isinstance(mapping, str) or mapping.strip() == "" or mapping == "UNRECORDED":
        defects.append("missing_version_mapping")
    if row.get("official_authenticity") != "PASS":
        defects.append("authenticity_not_pass")
    if row.get("independence_assessment") != "PASS":
        defects.append("independence_not_pass")
    if row.get("wording_unambiguous") is not True:
        defects.append("wording_not_unambiguous")
    candidate_class = row.get("candidate_class")
    if candidate_class in FORBIDDEN_CLASSES:
        defects.append("forbidden_class")
    primary_url = row.get("primary_url")
    candidate_url = row.get("candidate_url")
    if (
        isinstance(primary_url, str)
        and isinstance(candidate_url, str)
        and primary_url == candidate_url
    ):
        defects.append("same_url_repeat")
    if row.get("comparison_result") not in {
        "EXACT_BYTE_EQUAL",
        "NORMALIZED_BYTE_EQUAL",
    }:
        defects.append("comparison_not_equal")
    return defects
