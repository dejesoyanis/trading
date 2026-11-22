"""Scope checks for the narrow GitHub documentation retrieval.

These tests do not open a socket.
"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import e0_doc_scope as scope

LANDING = (
    "https://github.com/ibkr-campus/API-documentation/blob/main/"
    "fern/docs/landing-page/index.mdx?plain=1"
)
TWS = (
    "https://github.com/ibkr-campus/API-documentation/blob/main/"
    "fern/docs/tws-api/pages/doc/api-introduction.mdx?plain=1"
)
WEB = (
    "https://github.com/ibkr-campus/API-documentation/blob/main/"
    "fern/docs/web-api/pages/introduction/introduction.mdx?plain=1"
)


class ScopeTests(unittest.TestCase):
    def test_archived_edit_urls_are_in_scope(self) -> None:
        for url in (LANDING, TWS, WEB):
            classified = scope.classify_url(url)
            self.assertEqual(classified["allowed"], True, classified)
            self.assertEqual(classified["reasons"], [])
            self.assertEqual(classified["host"], "github.com")

    def test_leading_slash_is_not_traversal(self) -> None:
        classified = scope.classify_url(LANDING)
        self.assertNotIn("traversal", classified["reasons"])

    def test_blocked_hosts_and_forks_and_archives(self) -> None:
        blocked = [
            "https://raw.githubusercontent.com/ibkr-campus/API-documentation/main/fern/docs/landing-page/index.mdx",
            "https://objects.githubusercontent.com/ibkr-campus/API-documentation/main/file",
            "https://api.github.com/repos/ibkr-campus/API-documentation",
            "https://codeload.github.com/ibkr-campus/API-documentation/tar.gz/refs/heads/main",
            "https://github.com/other-user/API-documentation/blob/main/fern/docs/landing-page/index.mdx?plain=1",
            "https://github.com/ibkr-campus/API-documentation/archive/refs/heads/main.zip",
            "https://gitlab.com/ibkr-campus/API-documentation",
            "http://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/landing-page/index.mdx?plain=1",
            "https://user:token@github.com/ibkr-campus/API-documentation/blob/main/fern/docs/landing-page/index.mdx?plain=1",
            "https://github.com/ibkr-campus/API-documentation/blob/main/../secret?plain=1",
            "https://github.com/ibkr-campus/API-documentation/blob/main/fern/docs/landing-page/index.mdx?plain=1&other=1",
        ]
        for url in blocked:
            classified = scope.classify_url(url)
            self.assertEqual(classified["allowed"], False, url)

    def test_redirect_to_raw_host_is_not_followed(self) -> None:
        decision = scope.classify_redirect(
            LANDING,
            "https://raw.githubusercontent.com/ibkr-campus/API-documentation/main/fern/docs/landing-page/index.mdx",
        )
        self.assertEqual(decision["follow"], False)
        self.assertIn("host", decision["reasons"])

    def test_redirect_to_api_or_archive_is_not_followed(self) -> None:
        for location in (
            "https://api.github.com/repos/ibkr-campus/API-documentation/contents/fern",
            "https://github.com/ibkr-campus/API-documentation/archive/refs/heads/main.zip",
            "https://codeload.github.com/ibkr-campus/API-documentation/legacy.zip/refs/heads/main",
        ):
            decision = scope.classify_redirect(LANDING, location)
            self.assertEqual(decision["follow"], False, location)

    def test_in_scope_redirect_is_classified_without_a_request(self) -> None:
        decision = scope.classify_redirect(LANDING, TWS)
        self.assertEqual(decision["follow"], True)
        self.assertEqual(decision["host"], "github.com")

    def test_module_does_not_import_a_client(self) -> None:
        text = Path(scope.__file__).read_text(encoding="utf-8")
        imports = [
            line
            for line in text.splitlines()
            if line.startswith("import ") or line.startswith("from ")
        ]
        joined = "\n".join(imports)
        self.assertNotIn("http.client", joined)
        self.assertNotIn("urllib.request", joined)
        self.assertNotIn("socket", joined)


if __name__ == "__main__":
    unittest.main()
