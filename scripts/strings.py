#!/usr/bin/env python3
"""Writes the bundle's <language>.lproj folders from i18n/<language>.json.

    python3 scripts/strings.py dist/Lyn.app

Each language gets
  - Localizable.strings: the whole table (English text → translation), which the Swift windows read through
    Bundle.main (SwiftUI literals by themselves, other strings through L()),
  - InfoPlist.strings: the permission prompts and the workspace document name, looked up in the same table
    by their English text in Info.plist.
English gets an empty en.lproj, so macOS knows Lyn speaks it. The .lproj folders are also what makes macOS
show its own menu items (Services, Hide, Quit) and panels in Lyn's language. The Rust side compiles the same
JSON in (src/i18n.rs), so both always agree.
"""
import json
import plistlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Info.plist keys whose text is shown to people.
SHOWN = ["NSDocumentsFolderUsageDescription", "NSDesktopFolderUsageDescription", "NSDownloadsFolderUsageDescription",
         "NSAppleEventsUsageDescription", "NSCameraUsageDescription", "NSMicrophoneUsageDescription",
         "NSContactsUsageDescription", "NSCalendarsUsageDescription", "NSLocationUsageDescription",
         "NSPhotoLibraryUsageDescription"]


def main(app):
    resources = Path(app) / "Contents" / "Resources"
    info = plistlib.loads((Path(app) / "Contents" / "Info.plist").read_bytes())
    shown = {key: info[key] for key in SHOWN if key in info}
    workspace = info["UTExportedTypeDeclarations"][0]["UTTypeDescription"]
    for old in resources.glob("*.lproj"):
        shutil.rmtree(old)
    (resources / "en.lproj").mkdir(parents=True)
    (resources / "en.lproj" / "Localizable.strings").write_bytes(plistlib.dumps({}, fmt=plistlib.FMT_BINARY))
    for path in sorted((ROOT / "i18n").glob("*.json")):
        if path.name.startswith("."):
            continue
        table = {k: v for k, v in json.loads(path.read_text(encoding="utf-8")).items() if v}
        folder = resources / f"{path.stem}.lproj"
        folder.mkdir()
        (folder / "Localizable.strings").write_bytes(plistlib.dumps(table, fmt=plistlib.FMT_BINARY))
        plist = {key: table[text] for key, text in shown.items() if text in table}
        if workspace in table:
            plist["UTTypeDescription"] = table[workspace]
            plist["CFBundleTypeName"] = table[workspace]
        (folder / "InfoPlist.strings").write_bytes(plistlib.dumps(plist, fmt=plistlib.FMT_BINARY))
    print(f"strings: {len(list(resources.glob('*.lproj')))} languages")


if __name__ == "__main__":
    main(sys.argv[1])
