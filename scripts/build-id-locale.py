#!/usr/bin/env python3
"""Build src/i18n/locales/id/translation.json from flat `key=text` files.

Usage: python3 scripts/build-id-locale.py FILE [FILE...]

Keys missing from the files are left out, so i18next shows the English text for
them. A key English does not have, or one whose {{placeholders}} differ, stops
the build.
"""
import json
import re
import sys
from pathlib import Path

LOCALES = Path(__file__).resolve().parent.parent / "src/i18n/locales"
english = json.loads((LOCALES / "en/translation.json").read_text("utf-8"))


def lookup(key):
    node = english
    for part in key.split("."):
        if not isinstance(node, dict) or part not in node:
            return None
        node = node[part]
    return node if isinstance(node, str) else None


marks = lambda text: sorted(re.findall(r"\{\{\s*\w+\s*\}\}|</?\w+>", text))
out, problems = {}, []
for name in sys.argv[1:]:
    for line in Path(name).read_text("utf-8").splitlines():
        if not line.strip():
            continue
        key, text = line.split("=", 1)
        text = text.replace("\\n", "\n")
        source = lookup(key)
        if source is None:
            problems.append(f"unknown key: {key}")
            continue
        if marks(source) != marks(text):
            problems.append(f"placeholders differ: {key}: {source!r} -> {text!r}")
        node = out
        *path, last = key.split(".")
        for part in path:
            node = node.setdefault(part, {})
        node[last] = text
if problems:
    sys.exit("\n".join(problems))
target = LOCALES / "id/translation.json"
target.parent.mkdir(exist_ok=True)
target.write_text(json.dumps(out, ensure_ascii=False, indent=2) + "\n", "utf-8")
print("ok", sum(1 for _ in re.finditer(r'": "', target.read_text("utf-8"))))
