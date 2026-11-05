#!/usr/bin/env python3
"""Bundle upstream license and notice files from Cargo's resolved packages."""
import json
import pathlib
import shutil
import subprocess

root = pathlib.Path(__file__).resolve().parent.parent
metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", str(root / "Cargo.toml")]))
destination = root / "dist/Lyn.app/Contents/Resources/Licenses"
destination.mkdir(parents=True, exist_ok=True)
index = ["Lyn third-party dependencies", "", "Includes resolved dependencies for other platforms; not all are linked into this Mac build.", ""]
for package in sorted(metadata["packages"], key=lambda p: p["name"]):
    directory = pathlib.Path(package["manifest_path"]).parent
    name = f'{package["name"]}-{package["version"]}'
    index.append(f'{name}: {package.get("license") or "See bundled license file"}')
    candidates = set()
    for pattern in ("LICENSE*", "LICENCE*", "COPYING*", "NOTICE*"):
        candidates.update(directory.glob(pattern))
    if package.get("license_file"):
        candidates.add(directory / package["license_file"])
    for source in candidates:
        if source.is_file():
            target = destination / name
            target.mkdir(exist_ok=True)
            shutil.copy2(source, target / source.name)
(destination / "INDEX.txt").write_text("\n".join(index) + "\n")
