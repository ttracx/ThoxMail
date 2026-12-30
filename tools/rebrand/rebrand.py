#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 THOX.ai LLC
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Rename an upstream MailCraft tree to ThoxMail, the same way every time.

Run it on a clean checkout of upstream, commit the result on a branch that holds nothing else,
and merge that branch: only ThoxMail's own edits can then conflict (docs/DEVELOPMENT.md).

    python3 tools/rebrand/rebrand.py [ROOT]

What it never touches: copyright and authorship lines, licence and governance texts, upstream's
history (its log, release notes, issue links), and the byte labels of the mailbox, key-lock and
recovery-verifier formats, which are part of those formats and not a name anyone is shown: with
them, ThoxMail opens a mailbox MailCraft wrote.
"""
from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path

# Upstream's own legal, governance and history texts, and files ThoxMail writes by hand.
KEEP_TEXT = (
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "NOTICE.md", "TRADEMARKS.md", "CLA.md",
    "CODE_OF_CONDUCT.md", "GOVERNANCE.md", "CONTRIBUTING.md", "ROADMAP.md", "README.md",
    "CHANGELOG.md", "contributors/", "docs/log.d/", "docs/UPSTREAM", "docs/DEVELOPMENT.md",
    "docs/USER_GUIDE.md", "docs/QUICKSTART.md", "docs/ecosystem_map.md", "docs/thoxmail/",
    "packaging/release-notes.d/", "packaging/release-notes.md", "tools/rebrand/", ".agents/",
    ".github/tester-welcome.md", "assets/dictionaries/",
)

# Spans copied through unchanged, whatever they contain.
PROTECTED = re.compile(
    r"SPDX-FileCopyrightText:[^\n]*"
    r"|Copyright \(c\)[^\n]*"
    r"|(?:the )?MailCraft(?:'s)? contributors"
    r"|https://github\.com/(?:UCSLabs|UCS-Care-Group)/mailcraft/(?:issues|pull|discussions|commit)/\d+"
    r"|MailCraft (?:public-key lock|key lock|recovery verifier) v1"
    r"|MailCraft (?:index\\n|journal\\n|sealed|recovery key)"
    r"|MailCraft recovery: kit"
    r"|b\"MailCraft \""
    r"|(?i:based on|fork of|forked from|derived from) MailCraft"
)

# In order: the most specific first.
RENAMES = [
    # A comparison by length: the new prefix is a letter shorter.
    (re.compile(r'\.get\(\.\.12\)(?=[^\n]*"x-mailcraft-")'), '.get(.."x-mailcraft-".len())'),
    (re.compile(r"io\.github\.billsecond\.mailcraft"), "ai.thox.thoxmail"),
    (re.compile(r"io/github/billsecond/mailcraft"), "ai/thox/thoxmail"),
    (re.compile(r"work\.mailcraft\.android"), "ai.thox.thoxmail.android"),
    (re.compile(r"work/mailcraft/android"), "ai/thox/thoxmail/android"),
    (re.compile(r"work_mailcraft_android"), "ai_thox_thoxmail_android"),
    (re.compile(r"(?i)(?:UCSLabs|UCS-Care-Group|billsecond)/mailcraft"), "ttracx/ThoxMail"),
    (re.compile(r"mailcraft\.(?:work|me|pro)\b"), "thox.ai"),
    (re.compile(r"MAILCRAFT"), "THOXMAIL"),
    (re.compile(r"MailCraft"), "ThoxMail"),
    (re.compile(r"Mailcraft"), "Thoxmail"),
    (re.compile(r"mailCraft"), "thoxMail"),
    (re.compile(r"mailcraft"), "thoxmail"),
]


def rename(text: str) -> str:
    out, at = [], 0
    for span in PROTECTED.finditer(text):
        out.append(plain(text[at:span.start()]))
        out.append(span.group(0))
        at = span.end()
    out.append(plain(text[at:]))
    return "".join(out)


def plain(text: str) -> str:
    for pattern, to in RENAMES:
        text = pattern.sub(to, text)
    return text


def rename_path(path: str) -> str:
    return plain(path)


def tracked(root: Path) -> list[str]:
    listed = subprocess.run(["git", "-C", str(root), "ls-files", "-z"], check=True, capture_output=True)
    return [p for p in listed.stdout.decode("utf-8").split("\0") if p]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("root", nargs="?", default=".", type=Path)
    args = parser.parse_args()
    root: Path = args.root.resolve()

    texts = moves = 0
    for path in tracked(root):
        file = root / path
        if file.is_symlink() or not file.is_file():
            continue
        kept = path.startswith(KEEP_TEXT)
        if not kept:
            data = file.read_bytes()
            try:
                before = data.decode("utf-8") if b"\0" not in data else None
            except UnicodeDecodeError:
                before = None
            after = rename(before) if before is not None else None
            if after != before:
                texts += 1
                file.write_bytes(after.encode("utf-8"))
        to = path if kept else rename_path(path)
        if to != path:
            moves += 1
            (root / to).parent.mkdir(parents=True, exist_ok=True)
            subprocess.run(["git", "-C", str(root), "mv", path, to], check=True)
    # Folders the moves emptied: the workspace takes every folder under crates/ and apps/ for a crate.
    for folder in sorted((d for d in root.rglob("*") if d.is_dir() and ".git" not in d.parts), reverse=True):
        if not any(folder.iterdir()):
            folder.rmdir()
    print(f"renamed text in {texts} files, moved {moves} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
