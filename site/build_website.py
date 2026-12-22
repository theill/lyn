#!/usr/bin/env python3
"""Generates the static site for lyn.theill.com into website/.

English at /, the other eleven languages at /<lang>/, each with /support and /privacy. The text is in TEXT below, keyed by language like every
*.theill.com site, so a language is one more file (site/website_i18n/<lang>.py with a dict T) and its code in LANGS;
the language menu appears by itself once LANGS has more than one, and hreflang, the sitemap alternates and the
language router (site/site_lang_router.py) already cover every language in LANGS.

Pages are plain static files: no cookies, no analytics, no external fonts or CDNs. The one script copies the Homebrew
command. At the end the build runs
  - site/build_favicon.py (favicon.ico + icon-192.png from assets/icon.png),
  - site/build_llms.py (llms.txt + llms-full.txt from sitemap.xml and the built pages; facts in llms_site.json),
  - site/site_lang_router.py (_worker.js: language redirects, /en/… → /),
  - seo_check() (title 15-70, description 100-160, Open Graph, one <h1>),
  - the shared Lokal footer (master in ~/code/workbench/lokal-footer; never edit site/lokal_footer.py here).

    uv run --with pillow python3 site/build_website.py

and deploy with

    npx wrangler pages deploy website --project-name lyn-theill --branch main

The design is in site/field.py ("kornmod": a barley field at dusk with silent lightning), which also holds the CSS, the
script and the front page's English text; the other languages have theirs under "field" in site/website_i18n/<lang>.py.
site/field/ has the artwork: paint.py paints the scene, window-light.png and window-dark.png are 2360 x 1520 captures of
Lyn, and fonts/ is Ysabeau (SIL Open Font License), served from here. The download button points at the latest GitHub
release, so a release needs no rebuild; VERSION (from Cargo.toml) appears in the closing section and structured data.
"""
import hashlib
import html
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import field  # noqa: E402  the front page and the look

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
OUT = ROOT / "website"
ICON = ROOT / "assets" / "icon.png"
SITE = "https://lyn.theill.com"
HOST = "lyn.theill.com"
SUPPORT_MAIL = "lyn@theill.com"
REPO = "https://github.com/theill/lyn"
DOWNLOAD_URL = f"{REPO}/releases/latest/download/Lyn-macOS.zip"
BREW = "brew install --cask theill/lyn/lyn"
LASTMOD = "2026-12-22"  # bump when the page text changes
VERSION = re.search(r'^version\s*=\s*"([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.M).group(1)
LANGS = ["en", "da", "ja", "de", "fr", "es", "ko", "it", "nl", "sv", "nb", "pt"]
LANG_NAMES = {"en": "English", "da": "Dansk", "ja": "日本語", "de": "Deutsch", "fr": "Français", "es": "Español",
              "ko": "한국어", "it": "Italiano", "nl": "Nederlands", "sv": "Svenska", "nb": "Norsk bokmål",
              "pt": "Português (Brasil)"}
HTML_LANG = {"pt": "pt-BR"}


def html_lang(code):
    return HTML_LANG.get(code, code)


# Fixed footer strings shared by all of Peter's app sites (layout B); lokal_footer.py turns it into the shared design.
MADE_BY = {
    "en": "Made by {peter} as part of {lokal}, small apps that keep your data on your device.",
    "da": "Lavet af {peter} som en del af {lokal}, små apps, der holder dine data på din enhed.",
    "de": "Gemacht von {peter} als Teil von {lokal}, kleinen Apps, die deine Daten auf deinem Gerät lassen.",
    "fr": "Créé par {peter} dans le cadre de {lokal}, de petites apps qui gardent vos données sur votre appareil.",
    "es": "Hecho por {peter} como parte de {lokal}, apps pequeñas que guardan tus datos en tu dispositivo.",
    "ja": "制作：{peter}。データをデバイスの中にとどめる小さなアプリ集「{lokal}」のひとつです。",
    "ko": "만든 사람: {peter}. 데이터를 기기 안에 두는 작은 앱 모음 {lokal}의 하나입니다.",
    "it": "Creato da {peter} come parte di {lokal}, piccole app che tengono i tuoi dati sul tuo dispositivo.",
    "nl": "Gemaakt door {peter} als onderdeel van {lokal}, kleine apps die je gegevens op je apparaat houden.",
    "sv": "Gjord av {peter} som en del av {lokal}, små appar som håller dina data på din enhet.",
    "nb": "Laget av {peter} som en del av {lokal}, små apper som holder dataene dine på enheten din.",
    "pt": "Feito por {peter} como parte de {lokal}, apps pequenos que mantêm seus dados no seu dispositivo.",
}
FOOTER_LABEL = {"en": "Footer", "da": "Sidefod", "ja": "フッター", "de": "Fußzeile", "fr": "Pied de page", "es": "Pie de página",
                "ko": "바닥글", "it": "Piè di pagina", "nl": "Voettekst", "sv": "Sidfot", "nb": "Bunntekst", "pt": "Rodapé"}
MADE_BY_URL = f"https://www.theill.com/?utm_source={HOST}&amp;utm_medium=referral&amp;utm_campaign=footer"


def lokal_url(lang):
    return (f"https://lokal.theill.com/{'' if lang == 'en' else lang + '/'}"
            f"?utm_source={HOST}&amp;utm_medium=referral&amp;utm_campaign=footer")


def made_by_html(lang):
    peter = f'<a href="{MADE_BY_URL}" title="theill.com">Peter Theill</a>'
    lokal = f'<a href="{lokal_url(lang)}" title="lokal.theill.com">Lokal</a>'
    return html.escape(MADE_BY.get(lang, MADE_BY["en"]), quote=False).format(peter=peter, lokal=lokal)


M = f'<a href="mailto:{SUPPORT_MAIL}">{SUPPORT_MAIL}</a>'
ISSUES = f'<a href="{REPO}/issues">GitHub issues</a>'

TEXT = {
    "en": {
        "lang": "en", "locale": "en_US", "prefix": "/",
        "title": "Lyn – a quiet, quick, open-source terminal for the Mac",
        "description": "Lyn is a free, open-source terminal for macOS, written in Rust: real program icons in tabs "
                       "and panes, shells that survive restarts, no accounts or telemetry.",
        "og_tagline": "A quiet, quick terminal for the Mac.",
        "nav": [("#features", "Features"), ("#privacy", "Privacy"), ("#faq", "FAQ")],
        "support": "Support", "privacy": "Privacy", "nav_label": "Main menu", "lang_label": "Language",
        "github": "GitHub",
        "faq_title": "Questions and answers",
        "faq": [
            ("What does Lyn cost?", "Nothing. Lyn is free and open source under the MIT license, with no account and "
                                    "no paid version."),
            ("Which Macs does it run on?", "macOS 12 Monterey or later, on Apple Silicon and Intel. The app is signed "
                                           "with Developer ID and notarized by Apple, so it opens without a warning."),
            ("How do I keep it up to date?", "Choose Lyn › Check for Updates…. Lyn downloads the new version on your OK, "
                                             "checks its signature, swaps it in and restarts, and your shells keep "
                                             "running. With Homebrew, brew upgrade --cask lyn does the same."),
            ("Will my shell setup still work?", "Yes. Lyn starts your login shell with your own configuration and "
                                                "doesn't edit it. zsh gets the command journal and command colouring "
                                                "with no setup, fish 4 works by itself, and bash needs one line in "
                                                ".bashrc (see Support)."),
            ("Does it work with Claude Code?", "Yes. Claude Code gets its own icon in the tab and pane, Shift-Return "
                                               "works through the Kitty keyboard protocol, and Lyn turns Claude's "
                                               "requests for attention into macOS notifications."),
            ("What's missing?", "Lyn is version 0.5 and behaves like one. Kitty graphics and Sixel images aren't there "
                                "yet, and right-to-left and other complex scripts need work."),
            ("Who makes it?", "Peter Theill, in Denmark, as his own everyday terminal. Lyn is part of Lokal, small apps "
                              "that keep your data on your device."),
        ],
        "faq_more": f'Something else? See <a href="/support">Support</a> or open an issue on <a href="{REPO}/issues">GitHub</a>.',


        "footer_tagline": "A quiet, quick terminal for the Mac.",
        "privacy_seo_title": "Lyn privacy policy – no account, no telemetry, no network",
        "privacy_seo_description": "Lyn collects nothing: no account, no analytics and no network requests apart from those you ask for."
                                   " What it keeps stays on your Mac.",
        "privacy_title": "Privacy policy",
        "privacy_lead": "In short: Lyn collects nothing about you. It has no account, no telemetry and no server of "
                        "its own.",
        "privacy_body": [
            ("What Lyn sends over the network", [
                "Nothing by itself. When you choose Lyn › Check for Updates…, Lyn asks GitHub for the newest release "
                "and, on your OK, downloads it from GitHub. Unless you turn on the option below, that is the only "
                "connection Lyn makes, and GitHub's <a "
                "href=\"https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement\">privacy"
                " statement</a> applies to it.",
                "Icons from project websites (Settings › General) is off until you turn it on. When it's on and you "
                "open a project folder that has no icon, Lyn downloads one from the website named in the project's "
                "files and keeps a copy on your Mac. That website sees your IP address, as with any visit. When you "
                "run a development server, Lyn may ask it for its icon; that request stays on your Mac.",
                "The programs you run in Lyn make their own connections. Lyn doesn't see, log or relay them; it only "
                "draws the text they print.",
            ]),
            ("What stays on your Mac", [
                "Your settings, the saved workspace (tabs, names, colours, splits and folders), Lyn's shell "
                "integration files and any program icons you add are kept in ~/Library/Application Support/Lyn.",
                "The command journal and the output it captures are kept in memory only, per pane, and are gone when "
                "the pane closes or Lyn quits.",
                "The shell helper, lyn-host, keeps the last 4 MB of each shell's output in memory so a reopened Lyn "
                "can show it again. A shell nobody reattaches to within 10 minutes is ended, and its output with it.",
                "Your shell may keep its own history, as it does in any terminal.",
            ]),
            ("How Lyn is protected", [
                "Lyn is signed with an Apple Developer ID and notarized by Apple, so your Mac can check that it is the "
                "app we made and that nobody has changed it.",
                "lyn-host only serves your own Lyn: the same user on the Mac, and a process macOS confirms is signed "
                "by Lyn's developer with Lyn's bundle identifier. No other program can start shells through it.",
                "An update is installed only if it is signed by Lyn's developer and accepted by Gatekeeper.",
                "macOS asks you before programs in Lyn reach protected folders, the camera, the microphone or other "
                "apps, and you decide.",
                f"If you find a security problem, write to {M}.",
            ]),
            ("Downloads", [
                "Lyn is downloaded from GitHub, directly or through Homebrew, under their own terms. GitHub counts how "
                "often a release file is downloaded, without telling us who downloaded it.",
            ]),
            ("This website", [
                "This website sets no cookies and has no analytics or tracking. It is served by Cloudflare.",
            ]),
            ("Contact", [f"Questions about privacy go to {M}."]),
        ],
        "support_seo_title": "Lyn support – help with the open-source Mac terminal",
        "support_seo_description": "Help with Lyn for Mac: folder access, bash integration, program icons, Claude "
                                   "Code notifications, fonts, the Option key and where Lyn keeps its files.",
        "support_title": "Support",
        "support_lead": f"Lyn is open source, so questions and bugs are best raised as {ISSUES}, where others can "
                        f"find the answer too. You can also email {M}.",
        "contact_issues": "Bugs, questions and ideas",
        "contact_mail": "Anything you’d rather not post",
        "support_faq": [
            ("macOS asks whether Lyn may open a folder", [
                "Programs you run in Lyn ask for protected folders through Lyn, so macOS names Lyn. Choose Allow for "
                "the folders you work in. You can change it later in System Settings › Privacy & Security › Files and "
                "Folders."]),
            ("The command journal in bash", [
                "zsh needs no setup and fish 4 works by itself. For bash, add this line to ~/.bashrc:",
                "<code>[[ $TERM_PROGRAM == Lyn ]] &amp;&amp; source \"$HOME/Library/Application Support/Lyn/shell/lyn.bash\"</code>"]),
            ("Giving a program an icon", [
                "Lyn takes the icon of the app a program lives in, or of an installed app with the program's name. For "
                "anything else, put a PNG named after the program (for example <code>htop.png</code>) in "
                "~/Library/Application Support/Lyn/icons. It shows after you restart Lyn."]),
            ("Notifications from Claude Code", [
                "In Claude Code, choose /config › notifications › iTerm2 (OSC 9). Lyn then posts a macOS notification "
                "when Claude needs you in a pane you're not looking at, and clicking it takes you there."]),
            ("Changing the font", [
                "Add <code>font_family = \"JetBrains Mono\"</code> (or any installed family) to "
                "~/Library/Application Support/Lyn/config.toml. Lyn uses Menlo when it can't find the font. Text size "
                "is ⌘+ and ⌘−."]),
            ("The Option key as Meta", [
                "Open Settings (⌘,) and turn on Option as Alt under Keyboard if you use Meta shortcuts in Emacs or "
                "your shell."]),
            ("Where did my shells go?", [
                "After Lyn quits, its helper keeps your shells for 10 minutes. Open Lyn within that time and every pane "
                "comes back as it was; after that, panes start fresh in their saved folders."]),
        ],
        "notfound_title": "Page not found",
        "notfound_text": "The page you are looking for has moved or never existed.",
        "notfound_home": "Go to the front page",
    },
}

TEXT["en"]["field"] = field.TEXT_EN


def french(value):
    """No-break spaces before : ; ! ? and inside « » in the French text."""
    if isinstance(value, str):
        for mark in (":", ";", "!", "?", "»"):
            value = value.replace(" " + mark, " " + mark)
        return value.replace("« ", "« ")
    if isinstance(value, (list, tuple)):
        return type(value)(french(v) for v in value)
    if isinstance(value, dict):
        return {k: french(v) for k, v in value.items()}
    return value


# The other languages live in site/website_i18n/<lang>.py, each a dict T with the same keys as TEXT["en"].
for _code in list(LANGS):
    if _code in TEXT:
        continue
    _file = HERE / "website_i18n" / f"{_code}.py"
    if not _file.exists():
        print(f"website: no site/website_i18n/{_code}.py yet, building without {_code}")
        LANGS.remove(_code)
        continue
    _ns = {"SUPPORT_MAIL": SUPPORT_MAIL, "M": M, "ISSUES": ISSUES, "REPO": REPO}
    exec(_file.read_text(encoding="utf-8"), _ns)
    TEXT[_code] = _ns["T"]
if "fr" in TEXT:
    TEXT["fr"] = french(TEXT["fr"])
_missing = {code: sorted(set(TEXT["en"]) - set(TEXT[code])) for code in LANGS}
_missing |= {code: sorted(set(field.TEXT_EN) - set(TEXT[code]["field"])) for code in LANGS if "field" in TEXT[code]}
if any(_missing.values()):
    sys.exit("Missing website text keys: " + "; ".join(f"{c}: {', '.join(k)}" for c, k in _missing.items() if k))

ICONS = {
    "download": '<path d="M12 4v11m0 0l-4.5-4.5M12 15l4.5-4.5M5 19.5h14"/>',
    "check": '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
    "mail": '<rect x="3.5" y="5.5" width="17" height="13" rx="2.5"/><path d="M4 7l8 6 8-6"/>',
    "globe": '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c2.5 2.6 3.8 5.6 3.8 9s-1.3 6.4-3.8 9c-2.5-2.6-3.8-5.6-3.8-9S9.5 5.6 12 3z"/>',
    "code": '<path d="M8.5 7L3.5 12l5 5M15.5 7l5 5-5 5"/>',
    "issue": '<circle cx="12" cy="12" r="8.5"/><path d="M12 8v4.5"/><circle cx="12" cy="16" r=".6" fill="currentColor"/>',
    "arrow": '<path d="M5 12h14m-5-5l5 5-5 5"/>',
}


def icon(name, cls="ico"):
    return (f'<svg class="{cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" '
            f'stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{ICONS[name]}</svg>')


FOOTER_CSS = r"""
/* Footer (layout B, shared by every app site; lokal_footer.py restyles it) */
.site-footer { border-top: 1px solid var(--line); background: var(--bg-soft); padding: 40px 0; color: var(--ink-2); font-size: 15px; line-height: 1.5; }
.cta + .site-footer, main:has(> .cta:last-child) + .site-footer { border-top: 0; }
.site-footer p { margin: 0; }
.site-footer a { color: inherit; text-decoration: none; }
.footer-top { display: grid; grid-template-columns: minmax(0, 420px) auto; grid-template-areas: "brand links" "id lang"; justify-content: space-between; align-items: start; gap: 6px 40px; }
.footer-id { grid-area: id; display: grid; gap: 6px; }
.footer-brand { grid-area: brand; display: inline-flex; align-items: center; gap: 8px; justify-self: start; margin-bottom: 4px; font-size: 16px; font-weight: 600; }
.footer-brand img { width: 20px; height: 20px; filter: grayscale(1); opacity: .5; transition: filter .2s, opacity .2s; }
.footer-brand:hover img { filter: none; opacity: 1; }
.footer-made a { text-decoration: underline; text-decoration-color: transparent; text-underline-offset: 3px; transition: color .2s, text-decoration-color .2s; }
.footer-made a:hover, .footer-made a:focus-visible { color: var(--ink); text-decoration-color: currentColor; }
.footer-links { grid-area: links; justify-self: end; display: flex; flex-wrap: wrap; gap: 20px; }
.footer-lang { grid-area: lang; justify-self: end; margin-top: 10px; }
.footer-links a:hover { color: var(--ink); }
.language { position: relative; display: inline-block; }
.language summary { display: inline-flex; align-items: center; gap: 10px; height: 44px; padding: 0 16px 0 14px; border-radius: 999px; background: var(--card);
  border: 1px solid var(--line); color: var(--ink); font: 600 15px/1 var(--sans); list-style: none; cursor: pointer; }
.language summary::-webkit-details-marker { display: none; }
.language summary svg { width: 18px; height: 18px; flex: none; color: var(--ink-3); }
.language ul { position: absolute; bottom: calc(100% + 10px); right: 0; z-index: 5; min-width: 220px; margin: 0; padding: 6px; list-style: none;
  display: grid; gap: 2px; background: var(--card); border: 1px solid var(--line); border-radius: 18px; box-shadow: var(--shadow); }
.site-footer .language a { display: flex; justify-content: space-between; gap: 16px; padding: 10px 14px; border-radius: 12px; color: var(--ink); font-size: 16px; }
.site-footer .language a:hover { background: var(--accent-soft); }
@media (max-width: 760px) {
  .footer-top { grid-template-columns: minmax(0, 1fr) auto; grid-template-areas: "brand lang" "id id" "links links"; align-items: center; gap: 16px 24px; }
  .footer-brand, .footer-lang { margin: 0; }
  .footer-links { justify-self: start; padding-top: 16px; border-top: 1px solid var(--line); width: 100%; }
}
"""

# ---------------------------------------------------------------------------------------------------------------
# Images
# ---------------------------------------------------------------------------------------------------------------

def build_icons():
    img = Image.open(ICON).convert("RGBA")
    for size in (64, 224, 296):
        img.resize((size, size), Image.LANCZOS).save(OUT / "media" / f"icon-{size}.png", optimize=True)
    # Apple wants a full square on a solid background for the home screen.
    touch = Image.new("RGBA", (180, 180), (31, 42, 61, 255))
    touch.alpha_composite(img.resize((180, 180), Image.LANCZOS))
    touch.convert("RGB").save(OUT / "apple-touch-icon.png", optimize=True)
    return img


# ---------------------------------------------------------------------------------------------------------------
# Pages
# ---------------------------------------------------------------------------------------------------------------

PAGES = ("/", "/support", "/privacy")


def url_for(lang, path):
    if lang == "en":
        return path
    return f"/{lang}/" if path == "/" else f"/{lang}{path}"


def page(t, title, description, body, path, assets, body_class="", noindex=False, head_extra=""):
    lang = t["lang"]
    home_url = t["prefix"]
    here_url = url_for(lang, path or "/")
    alternates = ""
    if path:
        alternates = "".join(f'<link rel="alternate" hreflang="{c}" href="{SITE}{url_for(c, path)}">\n' for c in LANGS)
        alternates += f'<link rel="alternate" hreflang="x-default" href="{SITE}{url_for("en", path)}">\n'
    nav = "".join(f'<a href="{home_url}{href}">{label}</a>' for href, label in t["nav"])
    language_menu = ""
    if len(LANGS) > 1:
        current = ' aria-current="page"'
        items = "".join(f'<li><a href="{url_for(c, path or "/")}" hreflang="{c}" lang="{html_lang(c)}"'
                        f'{current if c == lang else ""}>{LANG_NAMES[c]}</a></li>' for c in LANGS)
        language_menu = (f'<nav class="footer-lang" aria-label="{t["lang_label"]}"><details class="language"><summary>'
                         f'{icon("globe", "globe")}<span>{LANG_NAMES[lang]}</span></summary><ul>{items}</ul></details></nav>')
    robots = '<meta name="robots" content="noindex">\n' if noindex else ""
    og_image = f"{SITE}/media/og-{lang}.png"
    canonical = f'<link rel="canonical" href="{SITE}{here_url}">\n' if path else ""
    og_url = f'<meta property="og:url" content="{SITE}{here_url}">\n' if path else ""
    return f"""<!doctype html>
<html lang="{html_lang(lang)}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{html.escape(title)}</title>
<meta name="description" content="{html.escape(description)}">
{robots}<meta name="color-scheme" content="light">
<meta name="theme-color" content="#0d1a2b">
{canonical}{alternates}<link rel="icon" href="/favicon.ico" sizes="48x48">
<link rel="icon" href="/icon-192.png" type="image/png" sizes="192x192">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<link rel="stylesheet" href="{assets['css']}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Lyn">
<meta property="og:locale" content="{t['locale']}">
<meta property="og:title" content="{html.escape(title)}">
<meta property="og:description" content="{html.escape(description)}">
{og_url}<meta property="og:image" content="{og_image}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="Lyn – {html.escape(t['og_tagline'])}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="{html.escape(title)}">
<meta name="twitter:description" content="{html.escape(description)}">
<meta name="twitter:image" content="{og_image}">
{field.head(lang)}{head_extra}</head>
<body class="{body_class}">
<header class="site-header"><div class="wrap">
  <a class="logo" href="{home_url}"><img src="/media/icon-224.png" width="38" height="38" alt="">Lyn</a>
  <nav aria-label="{t['nav_label']}">{nav}<a href="{url_for(lang, '/support')}">{t['support']}</a><a class="gh" href="{REPO}">{icon('code')}{t['github']}</a></nav>
</div></header>
<main>
{body}
</main>
<footer class="site-footer"><div class="wrap">
  <div class="footer-top">
    <a class="footer-brand" href="{home_url}"><img src="/media/icon-64.png" alt="" width="20" height="20">Lyn</a>
    <div class="footer-id">
      <p class="footer-tagline">{html.escape(t['footer_tagline'])}</p>
      <p class="footer-made">{made_by_html(lang)}</p>
    </div>
    <nav class="footer-links" aria-label="{FOOTER_LABEL.get(lang, 'Footer')}"><a href="{url_for(lang, '/support')}">{t['support']}</a><a href="{url_for(lang, '/privacy')}">{t['privacy']}</a></nav>
    {language_menu}
  </div>
</div></footer>
<script src="{assets['js']}" defer></script>
</body>
</html>
"""


def esc(s):
    return html.escape(s)


def field_context():
    return {"repo": REPO, "download": DOWNLOAD_URL, "brew": BREW, "version": VERSION, "url_for": url_for}


def home(t, assets):
    return page(t, t["title"], t["description"], field.home(t, field_context(), assets["media"]), "/", assets, "home",
                head_extra=app_jsonld(t))


def app_jsonld(t):
    data = {
        "@context": "https://schema.org", "@type": ["SoftwareApplication", "Product"], "name": "Lyn",
        "description": t["description"], "url": f"{SITE}{t['prefix']}", "image": f"{SITE}/media/icon-296.png",
        "operatingSystem": "macOS 12 or later", "applicationCategory": "DeveloperApplication",
        "softwareVersion": VERSION, "downloadUrl": DOWNLOAD_URL, "license": "https://opensource.org/licenses/MIT",
        "inLanguage": html_lang(t["lang"]),
        "author": {"@type": "Person", "name": "Peter Theill", "url": "https://www.theill.com"},
        "brand": {"@type": "Brand", "name": "Peter Theill"},
        "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD", "availability": "https://schema.org/InStock",
                   "url": DOWNLOAD_URL},
        "sameAs": [REPO],
    }
    return f'<script type="application/ld+json">{json.dumps(data, ensure_ascii=False)}</script>\n'


def privacy(t, assets):
    sections = "".join(f"<h2>{esc(h)}</h2>" + "".join(f"<p>{p}</p>" for p in ps) for h, ps in t["privacy_body"])
    body = field.text_page(assets["media"], esc(t["privacy_title"]), esc(t["privacy_lead"]), sections)
    return page(t, t["privacy_seo_title"], t["privacy_seo_description"], body, "/privacy", assets)


def support(t, assets):
    faq = "".join(f"<h2>{esc(q)}</h2>" + "".join(f"<p>{p}</p>" for p in ps) for q, ps in t["support_faq"])
    contacts = (f'<div class="contacts"><a class="contact" href="{REPO}/issues">{icon("issue")}'
                f'<span>github.com/theill/lyn/issues<small>{esc(t["contact_issues"])}</small></span></a>'
                f'<a class="contact" href="mailto:{SUPPORT_MAIL}">{icon("mail")}'
                f'<span>{SUPPORT_MAIL}<small>{esc(t["contact_mail"])}</small></span></a></div>')
    body = field.text_page(assets["media"], esc(t["support_title"]), t["support_lead"], contacts + faq)
    return page(t, t["support_seo_title"], t["support_seo_description"], body, "/support", assets)


def not_found(assets):
    en = TEXT["en"]
    body = field.text_page(assets["media"], esc(en["notfound_title"]), esc(en["notfound_text"]),
                           f'<p><a class="pill" href="/">{esc(en["notfound_home"])}</a></p>')
    return page(en, f"{en['notfound_title']} – Lyn", en["description"], body, None, assets, noindex=True)


def write(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")


HEADERS = """/*
  X-Content-Type-Options: nosniff
  X-Frame-Options: DENY
  Referrer-Policy: strict-origin-when-cross-origin
  Strict-Transport-Security: max-age=31536000; includeSubDomains
  Permissions-Policy: camera=(), microphone=(), geolocation=(), interest-cohort=(), browsing-topics=()
  Cross-Origin-Opener-Policy: same-origin
  Content-Security-Policy: default-src 'none'; style-src 'self'; img-src 'self'; font-src 'self'; script-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
/assets/*
  Cache-Control: public, max-age=31536000, immutable
/media/*
  Cache-Control: public, max-age=604800
/fonts/*
  Cache-Control: public, max-age=604800
"""


def asset(name, ext, content):
    content = content.strip() + "\n"
    href = f"/assets/{name}-{hashlib.sha256(content.encode()).hexdigest()[:10]}.{ext}"
    write(OUT / href.lstrip("/"), content)
    return href


def main():
    if OUT.exists():
        shutil.rmtree(OUT)
    (OUT / "media").mkdir(parents=True)
    assets = {"css": asset("site", "css", FOOTER_CSS + field.CSS), "js": asset("site", "js", field.JS), "media": field.Media(OUT)}
    field.fonts(OUT)

    icon_img = build_icons()
    for t in (TEXT[code] for code in LANGS):
        base = OUT / t["prefix"].strip("/")
        write(base / "index.html", home(t, assets))
        write(base / "privacy.html", privacy(t, assets))
        write(base / "support.html", support(t, assets))
        field.share_image(t, OUT, icon_img)
    write(OUT / "404.html", not_found(assets))

    write(OUT / "robots.txt", f"User-agent: *\nAllow: /\nSitemap: {SITE}/sitemap.xml\n")
    entries = ""
    for path in PAGES:
        links = "".join(f'<xhtml:link rel="alternate" hreflang="{c}" href="{SITE}{url_for(c, path)}"/>' for c in LANGS)
        links += f'<xhtml:link rel="alternate" hreflang="x-default" href="{SITE}{url_for("en", path)}"/>'
        for lang in LANGS:
            entries += f"  <url><loc>{SITE}{url_for(lang, path)}</loc><lastmod>{LASTMOD}</lastmod>{links}</url>\n"
    write(OUT / "sitemap.xml", '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" '
          'xmlns:xhtml="http://www.w3.org/1999/xhtml">\n' + entries + "</urlset>\n")
    write(OUT / "_headers", HEADERS)

    subprocess.run([sys.executable, str(HERE / "build_favicon.py"), str(ICON), str(OUT)], check=True)
    subprocess.run([sys.executable, str(HERE / "build_llms.py"), str(OUT)], check=True)
    # Worker: entry pages → the browser's language (once there are others), /en/... → the root.
    subprocess.run([sys.executable, str(HERE / "site_lang_router.py"), str(OUT), "--langs", ",".join(LANGS)], check=True)

    seo_check()
    files = [p for p in OUT.rglob("*") if p.is_file()]
    print(f"website/ written: {len(files)} files, {sum(p.stat().st_size for p in files) / 1024:.0f} KB")


def seo_check():
    problems = []
    for f in sorted(OUT.rglob("*.html")):
        text = f.read_text(encoding="utf-8")
        rel = f.relative_to(OUT)
        title = re.search(r"<title>(.*?)</title>", text, re.S)
        desc = re.search(r'<meta name="description" content="([^"]*)"', text)
        if not title or not 15 <= len(html.unescape(title.group(1))) <= 70:
            problems.append(f"{rel}: title length {len(html.unescape(title.group(1))) if title else 0}")
        if rel.name != "404.html" and (not desc or not 100 <= len(html.unescape(desc.group(1))) <= 160):
            problems.append(f"{rel}: description length {len(html.unescape(desc.group(1))) if desc else 0}")
        if text.count("<h1") != 1:
            problems.append(f"{rel}: {text.count('<h1')} h1")
        if 'property="og:image"' not in text:
            problems.append(f"{rel}: no og:image")
    print("seo_check:", "ok" if not problems else "\n  " + "\n  ".join(problems))


if __name__ == "__main__":
    main()

    # Lokal footer: newsletter sign-up and Lokal app icons, shared by every Lokal site.
    # Master copy and installer: ~/code/workbench/lokal-footer. Don't edit tools/lokal_footer.py here.
    import os as _lf_os, sys as _lf_sys
    _lf_sys.path.insert(0, _lf_os.path.dirname(_lf_os.path.abspath(__file__)))
    import lokal_footer
    lokal_footer.apply(_lf_os.path.join(_lf_os.path.dirname(_lf_os.path.abspath(__file__)), '../website'), 'lyn', ink='var(--ink)', bg='var(--bg-soft)')
