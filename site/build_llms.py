#!/usr/bin/env python3
"""Writes llms.txt and llms-full.txt (https://llmstxt.org) from the built website.

The master copy lives in ~/code/workbench/site-tools/llms/build_llms.py; install.py copies it into every site repo
(tools/build_llms.py, or wherever the repo keeps it). Don't edit a repo's copy: change the master and run install.py.

Run by the site's build after it has written the pages, so both files always match the site:
    python3 tools/build_llms.py [website-dir] [--full-only]

It reads sitemap.xml for the page list, then each page's <title>, meta description and main text.
English pages come first, then the other languages. --full-only skips llms.txt (for a site that writes its own).

The few facts that differ per app sit in llms_site.json next to this file (all keys optional):
    platform     "iPhone", "Mac, macOS 14 or later", ...                       (default "iPhone")
    store        the store's name in the platform line: "App Store" or "Mac App Store"   (default "App Store")
    store_line   the Optional link to the app's store page, "{name} on the App Store"    (default that)
    coming_soon  text in brackets after the platform while there's no store link, e.g.
                 "coming soon to the Mac App Store"                               (default none)
    summary      the "> " line under the name                    (default: the English home page's meta description)
    facts        more lines under the platform: "- Price: {price} once, ...". {price} is the price in the
                 home page's JSON-LD offer ("$4.99", "free"), so the line follows the structured data.

The app's own store links are the first apps.apple.com and play.google.com links without rel=nofollow, English
home page first. Links to other apps (a comparison's sources) must carry rel=nofollow, or they'd be taken for it.
No dependencies.
"""
from __future__ import annotations

import html
import json
import re
import sys
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urljoin, urlparse

LANG_NAMES = {"da": "Danish", "en": "English", "ja": "Japanese", "de": "German", "fr": "French",
              "es": "Spanish", "ko": "Korean", "it": "Italian", "nl": "Dutch", "sv": "Swedish",
              "nb": "Norwegian Bokmål", "pt": "Brazilian Portuguese", "pt-BR": "Brazilian Portuguese"}
OTHER_LANGS = [l for l in LANG_NAMES if l != "da"]
VOID_TAGS = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"}
SKIP_TAGS = {"script", "style", "noscript", "svg", "template", "button", "form", "select", "video", "audio",
             "iframe", "canvas", "picture"}
CHROME_TAGS = {"header", "nav", "footer"}
BLOCK = {"p", "div", "section", "article", "main", "li", "ul", "ol", "table", "tr", "blockquote", "figure",
         "figcaption", "details", "summary", "dl", "dt", "dd", "h1", "h2", "h3", "h4", "h5", "h6", "br", "hr"}
OPTIONAL = re.compile(r"(privacy|privatliv|support|hjaelp|help)(\.html)?/?$")
CURRENCY = {"USD": "$", "EUR": "€", "GBP": "£"}


class Page(HTMLParser):
    """Collects title, description, lang, store links, JSON-LD and the main content as Markdown."""

    def __init__(self, url: str):
        super().__init__(convert_charrefs=True)
        self.url = url
        self.title = ""
        self.description = ""
        self.lang = ""
        self.app_store = ""
        self.play = ""
        self.ld: list[str] = []
        self._in_title = False
        self._in_ld = False
        self._skip = 0
        # Depth inside an element that's decoration (aria-hidden) or a drawing (role=img, read by its label instead).
        self._hidden = 0
        self._chrome = 0
        self._has_main = False
        self._in_main = 0
        self._main: list[str] = []
        self._body: list[str] = []
        self._href: list[str | None] = []
        self._list_depth = 0

    # -- output helpers
    def _out(self, s: str):
        if self._in_main:
            self._main.append(s)
        if not self._chrome:
            self._body.append(s)

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag == "html":
            self.lang = (a.get("lang") or "").split("-")[0].lower()
        if tag == "title" and not self.title:  # the page's <title>, not an inline SVG's <title> further down
            self._in_title = True
        if tag == "meta" and (a.get("name") or "").lower() == "description":
            self.description = (a.get("content") or "").strip()
        if tag == "script" and a.get("type") == "application/ld+json":
            self._in_ld = True
            self.ld.append("")
        if tag == "a" and "nofollow" not in (a.get("rel") or ""):
            href = a.get("href") or ""
            if "apps.apple.com" in href and not self.app_store:
                self.app_store = href
            if "play.google.com" in href and not self.play:
                self.play = href
        if self._hidden:
            if tag not in VOID_TAGS:
                self._hidden += 1
            return
        if (a.get("aria-hidden") == "true" or a.get("role") == "img") and tag not in VOID_TAGS:
            self._hidden = 1
            if a.get("role") == "img" and a.get("aria-label") and not self._skip:
                self._out("\n\n" + a["aria-label"].strip() + "\n\n")
            return
        if tag in SKIP_TAGS:
            self._skip += 1
            return
        if self._skip:
            return
        if tag == "main":
            self._has_main = True
            self._in_main += 1
        if tag in CHROME_TAGS:
            self._chrome += 1
        if tag in ("ul", "ol"):
            self._list_depth += 1
        if tag in BLOCK:
            self._out("\n\n")
        if re.fullmatch(r"h[1-6]", tag):
            self._out("#" * int(tag[1]) + " ")
        elif tag == "li":
            self._out("  " * max(self._list_depth - 1, 0) + "- ")
        elif tag == "a":
            href = a.get("href")
            self._href.append(urljoin(self.url, href) if href and not href.startswith("#") else None)
            self._out("[")
        elif tag in ("strong", "b"):
            self._out("**")

    def handle_endtag(self, tag):
        if tag == "title":
            self._in_title = False
        if tag == "script":
            self._in_ld = False
        if self._hidden:
            if tag not in VOID_TAGS:
                self._hidden -= 1
            return
        if tag in SKIP_TAGS:
            self._skip = max(self._skip - 1, 0)
            return
        if self._skip:
            return
        if tag == "a":
            href = self._href.pop() if self._href else None
            self._out(f"]({href})" if href else "]")
        elif tag in ("strong", "b"):
            self._out("**")
        if tag in BLOCK:
            self._out("\n\n")
        if tag in ("ul", "ol"):
            self._list_depth = max(self._list_depth - 1, 0)
        if tag in CHROME_TAGS:
            self._chrome = max(self._chrome - 1, 0)
        if tag == "main":
            self._in_main = max(self._in_main - 1, 0)

    def handle_data(self, data):
        if self._in_ld:
            self.ld[-1] += data
            return
        if self._in_title:
            self.title += data
            return
        if self._skip or self._hidden:
            return
        self._out(re.sub(r"\s+", " ", data))

    def price(self) -> str:
        """The first JSON-LD offer's price as people write it: "$4.99", "€5.99", "free"; "" when there's none."""
        def offers(node):
            if isinstance(node, list):
                for n in node:
                    yield from offers(n)
            elif isinstance(node, dict):
                if node.get("@type") == "Offer" and "price" in node:
                    yield node
                for v in node.values():
                    yield from offers(v)
        for block in self.ld:
            try:
                data = json.loads(block)
            except ValueError:
                continue
            for offer in offers(data):
                amount, currency = str(offer["price"]), str(offer.get("priceCurrency", "USD"))
                if float(amount) == 0:
                    return "free"
                symbol = CURRENCY.get(currency)
                return f"{symbol}{amount}" if symbol else f"{amount} {currency}"
        return ""

    def markdown(self) -> str:
        text = "".join(self._main if self._has_main else self._body)
        text = re.sub(r"\[\s*\]\([^)]*\)|\[\s*\]", "", text)          # links without text (icons)
        text = re.sub(r"\[\s+", "[", text)
        text = re.sub(r"\s+\]", "]", text)
        text = re.sub(r"\*\*\s*\*\*", "", text)
        lines = [l.strip() for l in text.split("\n")]
        lines = [re.sub(r"^(#+|-)\s*$", "", l) for l in lines]           # empty headings/bullets
        text = "\n".join(lines)
        text = re.sub(r"\n(- [^\n]*)\n\n(?=- )", r"\n\1\n", text)       # tight lists
        for _ in range(3):
            text = re.sub(r"(\n- [^\n]*)\n\n(- )", r"\1\n\2", text)
        return re.sub(r"\n{3,}", "\n\n", text).strip()


def page_file(site: Path, path: str) -> Path | None:
    path = path.strip("/")
    for c in ([site / "index.html"] if not path else
              [site / path / "index.html", site / f"{path}.html", site / path]):
        if c.is_file():
            return c
    return None


def lang_of(path: str, page_lang: str) -> str:
    first = path.strip("/").split("/")[0].lower()
    if first in OTHER_LANGS or first == "zh-hans":
        return first
    return page_lang or "da"


def settings() -> dict:
    f = Path(__file__).resolve().parent / "llms_site.json"
    return json.loads(f.read_text(encoding="utf-8")) if f.is_file() else {}


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    full_only = "--full-only" in sys.argv
    site = Path(args[0]) if args else Path(__file__).resolve().parent.parent / "website"
    sitemap = (site / "sitemap.xml").read_text(encoding="utf-8")
    urls = [html.unescape(u) for u in re.findall(r"<loc>\s*([^<\s]+)\s*</loc>", sitemap)]
    if not urls:
        sys.exit("build_llms: no URLs in sitemap.xml")
    base = f"{urlparse(urls[0]).scheme}://{urlparse(urls[0]).netloc}"

    pages = []
    for url in urls:
        f = page_file(site, urlparse(url).path)
        if not f:
            print(f"build_llms: no file for {url}, skipped", file=sys.stderr)
            continue
        p = Page(url)
        p.feed(f.read_text(encoding="utf-8"))
        p.title = re.sub(r"\s+", " ", p.title).strip() or url
        pages.append((lang_of(urlparse(url).path, p.lang), url, p))
    order = {"en": 0, "da": 1}
    pages.sort(key=lambda t: order.get(t[0], 2))  # stable: sitemap order inside each language

    # llms-full.txt: every page in full
    full = []
    for lang, url, p in pages:
        full.append(f"# {p.title}\n\nURL: {url}\nLanguage: {LANG_NAMES.get(lang, lang)}\n\n{p.markdown()}\n")
    (site / "llms-full.txt").write_text("\n---\n\n".join(full), encoding="utf-8")

    if not full_only:
        s = settings()
        home = next((p for l, u, p in pages if l == "en" and urlparse(u).path.strip("/") in ("en", "")), pages[0][2])
        name = re.split(r"\s+[–—|-]\s+|:\s", home.title)[0].strip()
        langs = []
        for l, _, _ in pages:
            if l not in langs:
                langs.append(l)
        # English home page first (pages are sorted), so a link deep in another page can't win
        app_store = next((p.app_store for _, _, p in pages if p.app_store), "")
        play = next((p.play for _, _, p in pages if p.play), "")
        price = next((p.price() for _, _, p in pages if p.price()), "")
        store = s.get("store", "App Store")
        platform = f"- Platform: {s.get('platform', 'iPhone')}"
        if app_store:
            platform += f" ([{store}]({app_store}))"
        elif s.get("coming_soon"):
            platform += f" ({s['coming_soon']})"
        if play:
            platform += f" and Android ([Google Play]({play}))"
        out = [f"# {name}", "", f"> {s.get('summary') or home.description or home.title}", "", platform]
        for fact in s.get("facts", []):
            if "{price}" in fact and not price:
                sys.exit("build_llms: a fact says {price} but no page has a JSON-LD offer with a price")
            out.append(fact.replace("{price}", price))
        out.append("- Website languages: " + ", ".join(LANG_NAMES.get(l, l) for l in langs))
        out.append(f"- Full text of every page: {base}/llms-full.txt")
        main_pages = [(l, u, p) for l, u, p in pages if not OPTIONAL.search(urlparse(u).path)]
        optional = [(l, u, p) for l, u, p in pages if OPTIONAL.search(urlparse(u).path)]
        out += ["", "## Pages"]
        out += [f"- [{p.title}]({u})" + (f": {p.description}" if p.description else "") for _, u, p in main_pages]
        out += ["", "## Optional"]
        out += [f"- [{p.title}]({u})" for _, u, p in optional]
        if app_store:
            out.append(f"- [{s.get('store_line', '{name} on the App Store').format(name=name)}]({app_store})")
        if play:
            out.append(f"- [{name} on Google Play]({play})")
        (site / "llms.txt").write_text("\n".join(out) + "\n", encoding="utf-8")

    print(f"build_llms: {'llms-full.txt' if full_only else 'llms.txt + llms-full.txt'} from {len(pages)} pages")


if __name__ == "__main__":
    main()
