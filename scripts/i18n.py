#!/usr/bin/env python3
"""Lists every interface string in Lyn and checks the translations in i18n/.

    python3 scripts/i18n.py keys     # every English string, one JSON list
    python3 scripts/i18n.py check    # which strings each language is missing or no longer uses

A string is found where the code passes English text through the translation layer:
  - Rust: t("…") and tf("…", …), the menu titles in src/menu.rs, the palette's titles and categories in
    src/app/actions.rs and the tab color names in src/tab_style.rs,
  - Swift: SwiftUI literals (Text, Button, Toggle, Picker, Stepper, Label, accessibilityLabel/Hint, help)
    and L("…"),
  - the permission prompts and the workspace document name in scripts/bundle.sh's Info.plist.
A missing translation shows in English, so `check` is a to-do list, not a build failure.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LITERAL = r'"((?:[^"\\]|\\.)*)"'


def unescape(text):
    return json.loads(f'"{text}"') if "\\" in text else text


def rust_keys():
    keys = set()
    for path in list((ROOT / "src").rglob("*.rs")):
        source = path.read_text(encoding="utf-8")
        if path.name == "i18n.rs":
            continue
        for match in re.finditer(r'\btf?\(\s*' + LITERAL, source):
            keys.add(unescape(match.group(1)))
    menu = (ROOT / "src" / "menu.rs").read_text(encoding="utf-8")
    table = menu[menu.index("const MENUS"):menu.index("fn layout")]
    keys |= {unescape(m.group(1)) for m in re.finditer(r'(?:title:|run\(|native\(\s*)\s*' + LITERAL, table)}
    keys.add("Services")
    actions = (ROOT / "src" / "app" / "actions.rs").read_text(encoding="utf-8")
    catalog = actions[actions.index("const ACTIONS"):actions.index("serde_json::to_string")]
    keys |= {unescape(m.group(1)) for m in re.finditer(r'\(\s*' + LITERAL + r',\s*"[^"]*"', catalog)}
    keys |= {unescape(m.group(1)) for m in re.finditer(r'=>\s*\{?\s*\(\s*' + LITERAL, catalog)}
    keys |= {unescape(m.group(1)) for m in re.finditer(r'\(\s*\n\s*' + LITERAL + r',\n\s*"[a-z.]+",', catalog)}
    styles = (ROOT / "src" / "tab_style.rs").read_text(encoding="utf-8")
    keys |= set(re.findall(r'\("([A-Z][a-z]+)", \[', styles))
    return keys


def swift_keys():
    keys = set()
    calls = r'(?:Text|Button|Toggle|Picker|Stepper|Label|accessibilityLabel|accessibilityHint|help|L|shortcut)\(\s*' + LITERAL
    for path in (ROOT / "native").glob("*.swift"):
        if path.name == "ProgramIcons.swift":
            continue
        for match in re.finditer(calls, path.read_text(encoding="utf-8")):
            # Interpolated SwiftUI literals and bare symbols aren't interface text.
            if "\\(" in match.group(1):
                continue
            text = unescape(match.group(1))
            if not re.search(r"[A-Za-z]{2}", text) or text.startswith("/"):
                continue
            keys.add(text)
    return keys


def plist_keys():
    bundle = (ROOT / "scripts" / "bundle.sh").read_text(encoding="utf-8")
    keys = set(re.findall(r"UsageDescription</key><string>([^<]+)</string>", bundle))
    keys |= set(re.findall(r"<key>UTTypeDescription</key><string>([^<]+)</string>", bundle))
    return keys


# Names and symbols that read the same in every language.
SAME = {"Lyn", "⧉", "↗", "Menlo", "Claude Code", "esc", "Finished", "~/Projects/lyn", "cargo run --release",
        "/bin/zsh", "in 0.12s"}


def keys():
    return sorted((rust_keys() | swift_keys() | plist_keys()) - SAME)


def main():
    command = sys.argv[1] if len(sys.argv) > 1 else "check"
    every = keys()
    if command == "keys":
        print(json.dumps(every, ensure_ascii=False, indent=1))
        return
    problems = 0
    for path in sorted((ROOT / "i18n").glob("*.json")):
        if path.name.startswith("."):
            continue
        table = json.loads(path.read_text(encoding="utf-8"))
        missing = [k for k in every if not table.get(k)]
        unused = [k for k in table if k not in every]
        if missing or unused:
            problems += 1
            print(f"{path.stem}: {len(missing)} missing, {len(unused)} unused")
            for k in missing[:20]:
                print(f"  missing: {k}")
            for k in unused[:20]:
                print(f"  unused:  {k}")
    print(f"{len(every)} strings" + ("" if problems else ", every language complete"))


if __name__ == "__main__":
    main()
