#!/usr/bin/env python3
"""Validate sheet/problems.json (schema + online URL health).

Mirrors dsa_core::sheet::validate_sheet, loads chapter slugs from
content/curriculum.json, and checks every unique URL live unless --offline.
Standard library only.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import http.client
import json
import re
import socket
import sys
import urllib.error
import urllib.request
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SHEET = REPO_ROOT / "sheet" / "problems.json"
CURRICULUM = REPO_ROOT / "content" / "curriculum.json"

PLATFORMS = {"LeetCode", "GeeksforGeeks", "Code360", "NeetCode"}
DIFFICULTIES = {"Easy", "Medium", "Hard"}
SLUG_RE = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")

REQUEST_TIMEOUT = 15
MAX_WORKERS = 16
MAX_ATTEMPTS = 2

HEADERS = {
    "User-Agent": (
        "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 "
        "(KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"
    ),
    "Accept": "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
    "Accept-Language": "en-US,en;q=0.9",
}


def load_chapters() -> set[str]:
    data = json.loads(CURRICULUM.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        raise ValueError("curriculum root must be a JSON object")
    volumes = data.get("volumes", [])
    if not isinstance(volumes, list):
        raise ValueError("curriculum 'volumes' must be a list")
    slugs: set[str] = set()
    for volume in volumes:
        if not isinstance(volume, dict):
            raise ValueError("curriculum volume entries must be objects")
        chapters = volume.get("chapters", [])
        if not isinstance(chapters, list):
            raise ValueError("curriculum 'chapters' must be a list")
        for chapter in chapters:
            if not isinstance(chapter, dict):
                raise ValueError("curriculum chapter entries must be objects")
            slug = chapter.get("slug")
            if not isinstance(slug, str) or not slug.strip():
                raise ValueError("curriculum chapter slug must be a non-empty string")
            slugs.add(slug)
    if not slugs:
        raise ValueError("curriculum contains no chapter slugs")
    return slugs


def valid_host(host: str) -> bool:
    if not host or len(host) > 253:
        return False
    labels = host.split(".")
    for label in labels:
        if not 1 <= len(label) <= 63:
            return False
        if label[0] == "-" or label[-1] == "-":
            return False
        if not re.fullmatch(r"[A-Za-z0-9-]+", label):
            return False
    return True


def parse_https(url: Any) -> tuple[str, str] | None:
    if not isinstance(url, str) or not url.startswith("https://"):
        return None
    rest = url[len("https://") :]
    end = len(rest)
    for marker in "/?#":
        pos = rest.find(marker)
        if pos != -1 and pos < end:
            end = pos
    host, path = rest[:end], rest[end:]
    if not host or "@" in host or ":" in host:
        return None
    if not valid_host(host):
        return None
    return host, path


def host_is(host: str, domain: str) -> bool:
    host = host.lower()
    return host == domain or host.endswith("." + domain)


def code360_path(path: str) -> bool:
    rest = None
    for prefix in ("/code360", "/Code360"):
        if path.startswith(prefix):
            rest = path[len(prefix) :]
            break
    if rest is None:
        return False
    return rest == "" or rest[0] in "/?#"


def host_matches_platform(platform: str, url: Any) -> bool:
    parsed = parse_https(url)
    if parsed is None:
        return False
    host, path = parsed
    if platform == "LeetCode":
        return host_is(host, "leetcode.com")
    if platform == "GeeksforGeeks":
        return host_is(host, "geeksforgeeks.org")
    if platform == "NeetCode":
        return host_is(host, "neetcode.io")
    if platform == "Code360":
        return (host_is(host, "naukri.com") or host_is(host, "codingninjas.com")) and code360_path(path)
    return False


def classify_status(status: int, body: str = "") -> str:
    """Classify a final HTTP response by status only: 'ok', 'gated', or 'hard'.

    Only 200 is OK; 403/429 are gated; everything else (including 3xx, other
    4xx, and all 5xx) is a hard failure. Body keywords are never trusted.
    """
    if status == 200:
        return "ok"
    if status in (403, 429):
        return "gated"
    return "hard"


def is_retryable_status(status: int) -> bool:
    return status >= 500 or status in (408, 429)


class SchemaValidator:
    def __init__(self, chapters: set[str], expected: int) -> None:
        self.chapters = chapters
        self.expected = expected
        self.errors: list[str] = []
        self.urls: list[tuple[str, str]] = []
        self._ids: set[int] = set()
        self._slugs: set[str] = set()
        self._titles: set[str] = set()
        self._urls: set[str] = set()

    def error(self, where: str, message: str) -> None:
        self.errors.append(f"{where}: {message}")

    def validate(self, data: Any) -> list[str]:
        if not isinstance(data, list):
            self.errors.append("top-level JSON must be an array of problem objects")
            return self.errors
        if len(data) != self.expected:
            self.errors.append(f"expected {self.expected} problems, found {len(data)}")
        for index, item in enumerate(data):
            self.validate_problem(index, item)
        expected_ids = set(range(1, self.expected + 1))
        if self._ids != expected_ids:
            missing = sorted(expected_ids - self._ids)
            extra = sorted(self._ids - expected_ids)
            details = []
            if missing:
                details.append(f"missing {missing[:5]}" + ("..." if len(missing) > 5 else ""))
            if extra:
                details.append(f"unexpected {extra[:5]}" + ("..." if len(extra) > 5 else ""))
            self.error(
                "sheet",
                f"ids must be contiguous 1..={self.expected} ({'; '.join(details)})",
            )
        return self.errors

    def validate_problem(self, index: int, item: Any) -> None:
        base = f"problem[{index}]"
        if not isinstance(item, dict):
            self.error(base, "expected an object")
            return

        raw_id = item.get("id")
        slug = item.get("slug")
        parts = [base]
        if isinstance(raw_id, int) and not isinstance(raw_id, bool):
            parts.append(f"id={raw_id}")
        if isinstance(slug, str) and slug.strip():
            parts.append(f"slug='{slug}'")
        where = " ".join(parts)

        # id: positive integer, unique
        if "id" not in item:
            self.error(where, "missing required field 'id'")
        elif not isinstance(raw_id, int) or isinstance(raw_id, bool):
            self.error(where, "id must be an integer")
        elif raw_id <= 0:
            self.error(where, f"id {raw_id} must be positive")
        elif raw_id in self._ids:
            self.error(where, f"duplicate problem id {raw_id}")
        else:
            self._ids.add(raw_id)

        # slug: non-empty kebab-case, unique
        if "slug" not in item:
            self.error(where, "missing required field 'slug'")
        elif not isinstance(slug, str):
            self.error(where, "slug must be a string")
        elif not slug.strip():
            self.error(where, "slug must not be empty")
        else:
            if not SLUG_RE.fullmatch(slug):
                self.error(where, f"slug '{slug}' must be kebab-case (lowercase a-z, 0-9, single hyphens)")
            if slug in self._slugs:
                self.error(where, f"duplicate slug '{slug}'")
            else:
                self._slugs.add(slug)

        # title: non-empty string, unique
        title = item.get("title")
        if "title" not in item:
            self.error(where, "missing required field 'title'")
        elif not isinstance(title, str) or not title.strip():
            self.error(where, "title must be a non-empty string")
        elif title in self._titles:
            self.error(where, f"duplicate title '{title}'")
        else:
            self._titles.add(title)

        # description: non-empty string
        description = item.get("description")
        if "description" not in item:
            self.error(where, "missing required field 'description'")
        elif not isinstance(description, str) or not description.strip():
            self.error(where, "description must be a non-empty string")

        # difficulty enum
        difficulty = item.get("difficulty")
        if "difficulty" not in item:
            self.error(where, "missing required field 'difficulty'")
        elif not isinstance(difficulty, str) or difficulty not in DIFFICULTIES:
            self.error(where, f"difficulty {difficulty!r} must be one of Easy, Medium, Hard")

        # tags: 2-4 unique-entry lowercase kebab-case strings
        tags = item.get("tags")
        if "tags" not in item:
            self.error(where, "missing required field 'tags'")
        elif not isinstance(tags, list) or not tags:
            self.error(where, "tags must be a non-empty list of strings")
        elif any(not isinstance(tag, str) or not tag.strip() for tag in tags):
            self.error(where, "tags must be non-empty strings")
        else:
            if not 2 <= len(tags) <= 4:
                self.error(where, f"tags must contain 2 to 4 entries, found {len(tags)}")
            for tag in tags:
                if not SLUG_RE.fullmatch(tag):
                    self.error(where, f"tag '{tag}' must be lowercase kebab-case")

        # related_chapter: known chapter slug
        chapter = item.get("related_chapter")
        if "related_chapter" not in item:
            self.error(where, "missing required field 'related_chapter'")
        elif not isinstance(chapter, str) or not chapter.strip():
            self.error(where, "related_chapter must be a non-empty string")
        elif chapter not in self.chapters:
            self.error(where, f"related_chapter '{chapter}' is not a known chapter")

        # primary_link
        primary = item.get("primary_link")
        primary_platform: str | None = None
        if "primary_link" not in item:
            self.error(where, "missing required field 'primary_link'")
        elif not isinstance(primary, dict):
            self.error(where, "primary_link must be an object")
        else:
            primary_platform = self.validate_link(where, "primary_link", primary)
            is_free = primary.get("is_free")
            if "is_free" in primary and isinstance(is_free, bool) and not is_free:
                self.error(where, "primary_link must be free (is_free must be true)")

        # alternate_links: optional list default []
        alternates = item.get("alternate_links", [])
        if not isinstance(alternates, list):
            self.error(where, "alternate_links must be a list")
        else:
            if len(alternates) > 2:
                self.error(
                    where,
                    f"alternate_links may contain at most 2 entries, found {len(alternates)}",
                )
            for alt_index, alt in enumerate(alternates):
                if not isinstance(alt, dict):
                    self.error(where, f"alternate_links[{alt_index}] must be an object")
                else:
                    self.validate_link(where, f"alternate_links[{alt_index}]", alt)

        # is_premium_redirect: optional bool default false
        premium = item.get("is_premium_redirect", False)
        if not isinstance(premium, bool):
            self.error(where, "is_premium_redirect must be a boolean")
        elif premium and primary_platform == "LeetCode":
            self.error(where, "is_premium_redirect requires a non-LeetCode primary platform")

    def validate_link(self, where: str, label: str, link: dict[str, Any]) -> str | None:
        platform = link.get("platform")
        platform_ok = isinstance(platform, str) and platform in PLATFORMS
        if "platform" not in link:
            self.error(where, f"{label}: missing required field 'platform'")
        elif not platform_ok:
            self.error(
                where,
                f"{label}: platform {platform!r} must be one of LeetCode, GeeksforGeeks, Code360, NeetCode",
            )

        url = link.get("url")
        if "url" not in link:
            self.error(where, f"{label}: missing required field 'url'")
        elif not isinstance(url, str) or not url:
            self.error(where, f"{label}: url must be a non-empty string")
        else:
            if not url.startswith("https://"):
                self.error(where, f"{label}: url '{url}' must use https")
            elif parse_https(url) is None:
                self.error(where, f"{label}: url '{url}' is not a valid host url")
            elif platform_ok and not host_matches_platform(platform, url):
                self.error(
                    where,
                    f"{label}: url '{url}' host does not match platform {platform}",
                )
            if url in self._urls:
                self.error(where, f"{label}: duplicate url '{url}'")
            else:
                self._urls.add(url)
                self.urls.append((url, self._slug_for_display(where)))

        is_free = link.get("is_free")
        if "is_free" not in link:
            self.error(where, f"{label}: missing required field 'is_free'")
        elif not isinstance(is_free, bool):
            self.error(where, f"{label}: is_free must be a boolean")

        return platform if platform_ok else None

    @staticmethod
    def _slug_for_display(where: str) -> str:
        start = where.find("slug='")
        if start == -1:
            return where
        start += len("slug='")
        end = where.find("'", start)
        return where[start:end] if end != -1 else where[start:]


def describe_network_error(exc: BaseException) -> str:
    if isinstance(exc, urllib.error.URLError):
        reason = exc.reason
        if isinstance(reason, socket.gaierror):
            return f"DNS failure: {reason}"
        if isinstance(reason, (socket.timeout, TimeoutError)):
            return "timeout"
        return f"connection error: {reason}"
    if isinstance(exc, (socket.timeout, TimeoutError)):
        return "timeout"
    return f"connection error: {exc}"


def check_url(url: str, timeout: int = REQUEST_TIMEOUT, attempts: int = MAX_ATTEMPTS) -> tuple[str, str]:
    """Fetch a URL with GET, following redirects. Returns (category, detail).

    Retryable statuses/errors (5xx, 408, 429, network failures) are retried
    before final classification so a transient 503 is never mistaken for a gate.
    """
    for attempt in range(attempts):
        request = urllib.request.Request(url, headers=HEADERS, method="GET")
        try:
            with urllib.request.urlopen(request, timeout=timeout) as response:
                status = getattr(response, "status", None)
                if status is None:
                    status = response.getcode()
            if is_retryable_status(status) and attempt + 1 < attempts:
                continue
            return classify_status(status), f"HTTP {status}"
        except urllib.error.HTTPError as exc:
            status = exc.code
            try:
                exc.close()
            except Exception:
                pass
            if is_retryable_status(status) and attempt + 1 < attempts:
                continue
            return classify_status(status), f"HTTP {status}"
        except (urllib.error.URLError, socket.timeout, TimeoutError, OSError, http.client.HTTPException) as exc:
            if attempt + 1 < attempts:
                continue
            return "hard", describe_network_error(exc)
    return "hard", "exhausted attempts"


def verify_urls(
    entries: list[tuple[str, str]],
    workers: int = MAX_WORKERS,
) -> list[tuple[str, str, str, str]]:
    if not entries:
        return []

    def run(entry: tuple[str, str]) -> tuple[str, str, str, str]:
        url, slug = entry
        category, detail = check_url(url)
        return url, slug, category, detail

    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as executor:
        return list(executor.map(run, entries))


def resolve_paths(args: argparse.Namespace) -> tuple[Path, Path]:
    if args.file is None:
        sheet_path = DEFAULT_SHEET
    else:
        sheet_path = Path(args.file).expanduser()
        if not sheet_path.is_absolute():
            sheet_path = Path.cwd() / sheet_path
    return sheet_path, CURRICULUM


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=(
            "Validate the RustyLeet DSA Sheet JSON against the SheetProblem schema, "
            "and verify every unique URL live unless --offline is given."
        )
    )
    parser.add_argument(
        "--file",
        help="path to problems JSON (default: <repo>/sheet/problems.json; explicit relative paths resolve from cwd)",
    )
    parser.add_argument(
        "--offline",
        action="store_true",
        help="skip network URL checks; run schema validation only",
    )
    parser.add_argument(
        "--strict-gated",
        action="store_true",
        help="treat gated URLs (HTTP 403/429) as failures",
    )
    parser.add_argument(
        "--expected",
        type=int,
        default=520,
        metavar="N",
        help="expected number of problems (default: 520)",
    )
    args = parser.parse_args(argv)

    sheet_path, curriculum_path = resolve_paths(args)
    try:
        chapters = load_chapters()
    except (OSError, ValueError, TypeError, KeyError, AttributeError) as exc:
        print(f"FAIL: cannot load chapter slugs from {curriculum_path}: {exc}")
        return 1

    try:
        data = json.loads(sheet_path.read_text(encoding="utf-8"))
    except OSError as exc:
        print(f"FAIL: cannot read {sheet_path}: {exc}")
        return 1
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        schema_errors = [f"invalid input in {sheet_path}: {exc}"]
        print(f"SCHEMA: {schema_errors[0]}")
        print(f"FAIL: {len(schema_errors)} schema errors, 0 URL failures, 0 gated")
        return 1

    validator = SchemaValidator(chapters, args.expected)
    schema_errors = validator.validate(data)
    for err in schema_errors:
        print(f"SCHEMA: {err}")

    if schema_errors:
        print(f"FAIL: {len(schema_errors)} schema errors, 0 URL failures, 0 gated")
        return 1

    problem_count = len(data)
    if args.offline:
        print(f"PASS {problem_count} problems (offline schema check)")
        return 0

    results = verify_urls(validator.urls)
    hard_failures: list[tuple[str, str, str]] = []
    gated: list[tuple[str, str, str]] = []
    ok_count = 0
    for url, slug, category, detail in results:
        if category == "ok":
            ok_count += 1
        elif category == "gated":
            gated.append((url, slug, detail))
            print(f"GATED {detail} {url} ({slug})")
        else:
            hard_failures.append((url, slug, detail))
            print(f"FAIL {detail} {url} ({slug})")

    if hard_failures or (args.strict_gated and gated):
        print(
            f"FAIL: {len(schema_errors)} schema errors, "
            f"{len(hard_failures)} URL failures, {len(gated)} gated"
        )
        return 1

    print(
        f"PASS {problem_count} problems "
        f"({ok_count} URLs ok, {len(gated)} gated, 0 failed)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
