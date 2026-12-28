#!/usr/bin/env python3
"""Checks the pages of rules, docs/rules/**/*.md, against the repository, and the length of the documents that steer the work.

What a page is, and how a rule changes, is in docs/rules/README.md, which is not a page itself.

A page opens with its title, then says which files it concerns:

    # When the engine draws

    Concerns: `crates/app/src/windowed.rs`, `crates/gpu`

Its rules are the items `- **Name.** ...`; those under `## Not built yet` name what does not exist yet.
Refused: a page of another form or too long, and a rule in force that cites a path or a name that no
file of the repository holds any more. It cannot tell that a rule is true: the review does.

    scripts/rules.py             check every page
    scripts/rules.py <path>...   list the pages that concern these files
"""

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MOST_WORDS = 1000
# What is read whole: the file, the most it may hold, of what.
SHORT = [("AGENTS.md", 120, "lines"), ("docs/PLAN.md", 1500, "words"), ("docs/ROADMAP.md", 4000, "words")]
CODE = re.compile(r"`([^`\n]+)`")
# A name that only code gives: `Surface::has_room`, `MAX_WAITS`, `has_room()`, `DrawList`.
NAME = re.compile(r"^(?:\w+(?:::|\.))*(\w+)(?:\(\))?$")
CODE_LIKE = re.compile(r"_|::|\(\)|[a-z][A-Z]")
# What a build makes: git never holds it, so a page may cite it.
BUILT = "target/"
# A file named alone, but for a document: another repository's may be cited.
FILE_LIKE = re.compile(r"^[\w-][\w.-]*\.(?:json|kts?|lock|nix|py|rs|sh|toml|ts|ya?ml)$")
PATH_LIKE = re.compile(r"^(?![~$/])[\w.@-]+(?:/[\w.@*-]+)+/?$")


def tracked(root):
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        cwd=root, capture_output=True, check=True, text=True,
    ).stdout
    return [name for name in listed.split("\0") if name and (root / name).is_file()]


def words_of(root, files):
    """Every word of the repository's files, Markdown left out: a name that documents alone hold is gone."""
    words = set()
    for name in files:
        if not name.endswith(".md"):
            words.update(re.findall(r"\w+", (root / name).read_text(encoding="utf-8", errors="ignore")))
            words.update(re.findall(r"\w+", name))
    return words


def holds(path, name):
    """Whether `name` is this path or below it; a `*` stands for any part of a file's or a folder's name."""
    return path == "." or re.match(re.escape(path.rstrip("/")).replace(r"\*", "[^/]*") + r"(/|$)", name) is not None


def exists(path, files):
    return any(holds(path, name) for name in files)


def concerned(text):
    line = re.search(r"^Concerns: (.+(?:\n(?!\n).+)*)", text, re.MULTILINE)
    return CODE.findall(line.group(1)) if line else []


def problems_of(text, files, words):
    problems = []
    if not re.match(r"# .+\n", text):
        problems.append("its first line is not a title")
    paths = concerned(text)
    if not paths:
        problems.append("no line `Concerns:` with the files it is about, between backticks")
    problems += [f"it concerns `{path}`, which does not exist" for path in paths if not exists(path, files)]
    in_force = re.sub(r"^## Not built yet$.*?(?=^## |\Z)", "", text, flags=re.MULTILINE | re.DOTALL)
    if "\n- **" not in text:
        problems.append("it holds no rule, `- **Name.** ...`")
    for cited in dict.fromkeys(CODE.findall(in_force)):
        name = NAME.match(cited)
        if PATH_LIKE.match(cited):
            if cited not in paths and not cited.startswith(BUILT) and not exists(cited, files):
                problems.append(f"`{cited}` does not exist: correct the rule, or move it under `## Not built yet`")
        elif FILE_LIKE.match(cited):
            if not any(file.rsplit("/", 1)[-1] == cited for file in files):
                problems.append(f"no file is named `{cited}`: correct the rule, or move it under `## Not built yet`")
        elif name and CODE_LIKE.search(cited) and not words.issuperset(re.findall(r"\w+", cited)):
            problems.append(f"nothing is named `{cited}` any more: correct the rule, or move it under `## Not built yet`")
    count = len(re.sub(r"\]\([^)]*\)", "]", text).split())
    if count > MOST_WORDS:
        problems.append(f"{count} words, more than {MOST_WORDS}: cut it by question")
    return problems


def too_long(root):
    problems = []
    for name, most, unit in SHORT:
        if (root / name).is_file():
            text = (root / name).read_text(encoding="utf-8")
            count = len(text.splitlines() if unit == "lines" else text.split())
            if count > most:
                problems.append(f"{name}: {count} {unit}, more than {most}: it is read whole, so cut it")
    return problems


def pages(root):
    folder = root / "docs" / "rules"
    return sorted(page for page in folder.rglob("*.md") if page != folder / "README.md")


def concerning(root, asked):
    """The pages that name one of these paths, a folder above it or a file below it."""
    found = []
    for page in pages(root):
        for path in concerned(page.read_text(encoding="utf-8")):
            if any(holds(path, one) or holds(one, path) for one in asked):
                found.append(page.relative_to(root).as_posix())
                break
    return found


def in_repository(root, here, written):
    """The path from the repository's root, or None when it leads out of it."""
    path = Path(os.path.normpath(here / written))
    return path.relative_to(root).as_posix() if path.is_relative_to(root) else None


def main():
    if sys.argv[1:]:
        asked = []
        for written in sys.argv[1:]:
            path = in_repository(ROOT, Path.cwd(), written)
            if path is None:
                sys.exit(f"{written}: outside this repository, {ROOT}")
            if not (ROOT / path).exists():
                print(f"{written}: no such file yet", file=sys.stderr)
            asked.append(path)
        print("\n".join(concerning(ROOT, asked)) or "no page concerns them")
        return
    files = tracked(ROOT)
    words = words_of(ROOT, files)
    failed = False
    for problem in too_long(ROOT):
        print(problem, file=sys.stderr)
        failed = True
    for page in pages(ROOT):
        for problem in problems_of(page.read_text(encoding="utf-8"), files, words):
            print(f"{page.relative_to(ROOT)}: {problem}", file=sys.stderr)
            failed = True
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
