#!/usr/bin/env python3
"""URL scope checks for the TRD-ARCH-03B.5.3 documentation retrieval.

This module does not open a socket, send a cookie, or follow a redirect.
A caller may retrieve a URL only after `classify_url` reports `allowed`.
"""

from __future__ import annotations

from urllib.parse import urljoin, urlsplit

HOST = "github.com"
REPO_PATH = "/ibkr-campus/API-documentation"
BLOCKED_HOSTS = frozenset(
    {
        "raw.githubusercontent.com",
        "objects.githubusercontent.com",
        "api.github.com",
        "codeload.github.com",
        "gist.github.com",
        "github.io",
        "interactivebrokers.github.io",
        "www.interactivebrokers.com",
        "ibkrcampus.com",
        "ibkrguides.com",
        "www.ibkrguides.com",
        "api.ibkr.com",
    }
)
BLOCKED_SEGMENTS = frozenset(
    {
        "archive",
        "releases",
        "release-assets",
        "zipball",
        "tarball",
        "info",
        "git-upload-pack",
        "git-receive-pack",
    }
)
ALLOWED_QUERIES = frozenset({"", "plain=1"})


def _fail(reasons: list[str], reason: str) -> None:
    if reason not in reasons:
        reasons.append(reason)


def classify_url(url: str) -> dict[str, object]:
    """Return whether one absolute URL is inside the authorized GitHub path."""
    reasons: list[str] = []
    if not isinstance(url, str) or url == "":
        return {
            "allowed": False,
            "reasons": ["empty"],
            "host": None,
            "path": None,
            "query": None,
            "url": url,
        }
    if "\\" in url or "\n" in url or "\r" in url or "\x00" in url:
        _fail(reasons, "unsafe_character")
    parts = urlsplit(url)
    host = parts.hostname.lower() if isinstance(parts.hostname, str) else None
    path = parts.path or ""
    if parts.scheme != "https":
        _fail(reasons, "scheme")
    if parts.username is not None or parts.password is not None:
        _fail(reasons, "userinfo")
    if host is None:
        _fail(reasons, "host")
    elif host in BLOCKED_HOSTS or host.endswith(".githubusercontent.com") or host.endswith(".github.io"):
        _fail(reasons, "host")
    elif host != HOST:
        _fail(reasons, "host")
    if parts.port not in (None, 443):
        _fail(reasons, "port")
    if path != REPO_PATH and not path.startswith(REPO_PATH + "/"):
        _fail(reasons, "path")
    raw_segments = path.split("/")
    if raw_segments and raw_segments[0] == "":
        raw_segments = raw_segments[1:]
    if any(segment in ("", ".", "..") for segment in raw_segments):
        _fail(reasons, "traversal")
    segments = [segment for segment in raw_segments if segment != ""]
    if any(segment in BLOCKED_SEGMENTS for segment in segments):
        _fail(reasons, "archive_or_api_endpoint")
    if path.endswith(".git") or path.endswith(".zip") or path.endswith(".tar.gz"):
        _fail(reasons, "archive_or_api_endpoint")
    if parts.query not in ALLOWED_QUERIES:
        _fail(reasons, "query")
    if parts.fragment:
        _fail(reasons, "fragment")
    return {
        "allowed": not reasons,
        "reasons": reasons,
        "host": host,
        "path": path,
        "query": parts.query,
        "url": url,
    }


def classify_redirect(current_url: str, location: str) -> dict[str, object]:
    """Resolve one Location value and refuse anything outside the path scope.

    `follow` is true only when the resolved URL would itself be allowed.
    This function does not request that URL.
    """
    if not isinstance(location, str) or location.strip() == "":
        return {
            "follow": False,
            "reasons": ["empty_location"],
            "url": None,
            "allowed": False,
        }
    absolute = urljoin(current_url, location.strip())
    classified = classify_url(absolute)
    classified["follow"] = bool(classified["allowed"])
    return classified
