#!/usr/bin/env python3
"""Audits the Obsidian vault: broken links (alias-aware), orphans, duplicate names.

Usage: python3 scripts/vault-audit.py [--strict]
Exits 1 with --strict when there are broken links.
"""

import collections
import os
import re
import sys

ROOT = os.path.join(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "knowledge", "vault"
)
LINK = re.compile(r"\[\[([^\]|#]+)")


def read_aliases(text: str) -> set[str]:
    if not text.startswith("---"):
        return set()
    end = text.find("\n---", 3)
    if end == -1:
        return set()
    aliases: set[str] = set()
    in_aliases = False
    for line in text[3:end].splitlines():
        stripped = line.strip()
        if stripped.startswith("aliases:"):
            in_aliases = True
            inline = stripped.partition(":")[2].strip()
            if inline:
                aliases.update(a.strip().strip("\"'") for a in inline.strip("[]").split(",") if a.strip())
            continue
        if in_aliases and stripped.startswith("- "):
            aliases.add(stripped[2:].strip().strip("\"'"))
        elif in_aliases and stripped and not stripped.startswith("#"):
            in_aliases = False
    return aliases


def main() -> int:
    notes: dict[str, str] = {}
    aliases: dict[str, str] = {}
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = [d for d in dirnames if d != ".obsidian"]
        for filename in filenames:
            if not filename.endswith(".md"):
                continue
            path = os.path.join(dirpath, filename)
            name = os.path.splitext(filename)[0]
            notes[name] = path
            with open(path, encoding="utf-8", errors="replace") as handle:
                text = handle.read()
            for alias in read_aliases(text):
                aliases.setdefault(alias, name)

    incoming: collections.Counter[str] = collections.Counter()
    broken: dict[str, set[str]] = collections.defaultdict(set)
    for name, path in notes.items():
        with open(path, encoding="utf-8", errors="replace") as handle:
            text = handle.read()
        for match in LINK.findall(text):
            target = match.strip().split("/")[-1]
            if target in notes:
                incoming[target] += 1
            elif target in aliases:
                incoming[aliases[target]] += 1
            else:
                broken[name].add(target)

    duplicates = collections.Counter(os.path.basename(p) for p in notes.values())
    orphans = sorted(n for n in notes if incoming[n] == 0)

    print(f"notas: {len(notes)}")
    print(f"notas órfãs: {len(orphans)}")
    for orphan in orphans:
        print(f"  ÓRFÃ {orphan}")
    print(f"notas com links quebrados: {len(broken)}")
    for source, targets in sorted(broken.items()):
        for target in sorted(targets):
            print(f"  QUEBRADO {source} -> {target}")
    if any(count > 1 for count in duplicates.values()):
        print("nomes duplicados:")
        for name, count in duplicates.items():
            if count > 1:
                print(f"  DUPLICADO {name} ({count})")
    return 1 if broken and "--strict" in sys.argv else 0


if __name__ == "__main__":
    sys.exit(main())
