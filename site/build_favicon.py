#!/usr/bin/env python3
"""Writes favicon.ico (16, 32 and 48 px) and icon-192.png into a built site from the app's 1024 px icon.

Google shows a site's favicon in Search and Search Console, and it asks /favicon.ico first. Without a real file there,
Cloudflare Pages answers /favicon.ico with an HTML page. The site's build script runs this at the end, and the page
head links both files:

    <link rel="icon" href="/favicon.ico" sizes="48x48">
    <link rel="icon" href="/icon-192.png" type="image/png" sizes="192x192">

    python3 tools/build_favicon.py <icon-1024.png> <site-dir>

Resizes with sips on macOS, else Pillow, else ImageMagick (magick). With none of them (a cloud box), it keeps the
favicon files already in <site-dir> and exits 0, so the build still works. The .ico holds PNG images, which every
current browser and Google read. One copy for all apps: ~/code/workbench/site-tools/build_favicon.py.
"""
import io
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

try:
    from PIL import Image
except ImportError:
    Image = None


def resizer():
    """The first available way to resize, or None."""
    if shutil.which("sips"):
        return "sips"
    if Image is not None:
        return "pillow"
    if shutil.which("magick"):
        return "magick"
    return None


def resized(how: str, source: Path, size: int, folder: Path) -> bytes:
    if how == "pillow":
        with Image.open(source) as image:
            out = io.BytesIO()
            image.convert("RGBA").resize((size, size), Image.LANCZOS).save(out, "PNG")
            return out.getvalue()
    out = folder / f"{size}.png"
    if how == "sips":
        command = ["sips", "-s", "format", "png", "-z", str(size), str(size), str(source), "--out", str(out)]
    else:
        command = ["magick", str(source), "-resize", f"{size}x{size}", f"PNG32:{out}"]
    subprocess.run(command, check=True, capture_output=True)
    return out.read_bytes()


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    source, site = Path(sys.argv[1]), Path(sys.argv[2])
    how = resizer()
    if how is None:
        kept = [n for n in ("favicon.ico", "icon-192.png") if (site / n).exists()]
        print("build_favicon: skipped (no sips, Pillow or magick), kept", ", ".join(kept) or "nothing")
        return
    with tempfile.TemporaryDirectory() as tmp:
        images = [(size, resized(how, source, size, Path(tmp))) for size in (16, 32, 48)]
        (site / "icon-192.png").write_bytes(resized(how, source, 192, Path(tmp)))
    header = struct.pack("<HHH", 0, 1, len(images))
    offset = len(header) + 16 * len(images)
    entries, data = b"", b""
    for size, png in images:
        entries += struct.pack("<BBBBHHII", size, size, 0, 0, 1, 32, len(png), offset + len(data))
        data += png
    (site / "favicon.ico").write_bytes(header + entries + data)
    print(f"build_favicon: favicon.ico + icon-192.png ({how})")


if __name__ == "__main__":
    main()
