#!/usr/bin/env python3
"""Validate changelog release headings and ensure release tags have an entry."""
from __future__ import annotations

import datetime as dt
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADING = re.compile(r"^## \[(\d+\.\d+\.\d+)\] — (\d{4}-\d{2}-\d{2})$", re.MULTILINE)
TAG = re.compile(r"^v?(\d+\.\d+\.\d+)$")


def validate(text: str, tag: str | None = None) -> list[str]:
    errors: list[str] = []
    matches = list(HEADING.finditer(text))
    if not matches:
        return ["CHANGELOG.md has no release headings in the required format: ## [X.Y.Z] — YYYY-MM-DD"]

    versions: set[str] = set()
    for index, match in enumerate(matches):
        version, date_text = match.groups()
        if version in versions:
            errors.append(f"duplicate changelog release version: {version}")
        versions.add(version)
        try:
            dt.date.fromisoformat(date_text)
        except ValueError:
            errors.append(f"invalid release date for {version}: {date_text}")
        end = matches[index + 1].start() if index + 1 < len(matches) else len(text)
        section = text[match.end():end]
        if not re.search(r"^### (Added|Changed|Fixed|Breaking Changes|Limitations|Release Status)$", section, re.MULTILINE):
            errors.append(f"release {version} must contain at least one recognized ### section")

    if tag:
        parsed = TAG.fullmatch(tag)
        if not parsed:
            errors.append(f"release tag must use vX.Y.Z semantic version form, got: {tag}")
        elif parsed.group(1) not in versions:
            errors.append(f"release tag {tag} has no matching CHANGELOG.md entry")
    return errors


def main() -> int:
    changelog = ROOT / "CHANGELOG.md"
    try:
        text = changelog.read_text(encoding="utf-8")
    except OSError as error:
        print(f"cannot read CHANGELOG.md: {error}", file=sys.stderr)
        return 1

    ref = os.environ.get("GITHUB_REF", "")
    tag = ref.removeprefix("refs/tags/") if ref.startswith("refs/tags/") else None
    errors = validate(text, tag)
    if errors:
        for error in errors:
            print(f"changelog validation: {error}", file=sys.stderr)
        return 1
    print("Changelog OK: release headings, dates, sections and tag mapping are valid.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
