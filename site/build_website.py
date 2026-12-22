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

Screenshots: release/launch/shots/*.png, 2360 × 1520 window captures with transparent corners. They become WebP at a
few widths plus a PNG fallback in website/media/, with a content hash in the name, so new captures and a rebuild are
all it takes. The download button points at the latest GitHub release, so a release needs no rebuild; VERSION (from
Cargo.toml) only appears in the requirements line and the structured data.

Design: Lyn's own. The icon's night blue and its pale lightning for the hero and the privacy panel, the light
window's cool grey for the page, San Francisco for text and the system monospace font for anything typed, with the
prompt's ❯ in front of section labels.
"""
import hashlib
import html
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
OUT = ROOT / "website"
ICON = ROOT / "assets" / "icon.png"
SHOTS = ROOT / "release" / "launch" / "shots"
SITE = "https://lyn.theill.com"
HOST = "lyn.theill.com"
SUPPORT_MAIL = "lyn@theill.com"
REPO = "https://github.com/theill/lyn"
DOWNLOAD_URL = f"{REPO}/releases/latest/download/Lyn-macOS.zip"
BREW = "brew install --cask theill/lyn/lyn"
LASTMOD = "2026-12-11"  # bump when the page text changes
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
        "og_lines": ["A quiet, quick", "terminal for the Mac."],
        "nav": [("#features", "Features"), ("#privacy", "Privacy"), ("#faq", "FAQ")],
        "support": "Support", "privacy": "Privacy", "nav_label": "Main menu", "lang_label": "Language",
        "github": "GitHub",
        "eyebrow": "For Mac · Open source",
        "promise": "A quiet, quick terminal.",
        "lead": "Lyn keeps the window calm and puts what runs in it first. Every tab and pane shows the real icon of "
                "its program, your shells keep running when Lyn quits, and nothing leaves your Mac. Lyn is Danish "
                "for lightning.",
        "download": "Download for Mac", "download_sub": "Free · version {version}",
        "source": "View the source", "source_sub": "MIT licensed, on GitHub",
        "or_brew": "Or with Homebrew",
        "copy": "Copy", "copied": "Copied",
        "requirements": "macOS 12 or later · Apple Silicon and Intel · signed and notarized by Apple",
        "shot_alt": {
            "hero-light": "Lyn with three tabs in a rounded track and three panes: a git log, vim with its own dark "
                          "background, and a test run",
            "hero-dark": "The same Lyn window in dark appearance",
            "agents": "Claude Code in one pane with Claude's icon in the tab and the pane header; an inline image and "
                      "colour emoji in the other",
            "quit": "Lyn asking “Quit Lyn?”: a command is still running, and Lyn keeps your shells for ten minutes "
                    "after it quits",
        },
        "icons_kicker": "Tabs and panes",
        "icons_title": "See what runs where.",
        "icons_text": "Each tab is named after what runs in it and carries that program's own icon. Run claude and you "
                      "get Claude's; a tab with three panes fans out three small cards, one per pane.",
        "icons_points": ["Icons come from the program's app, or from a PNG you drop into Lyn's icons folder",
                         "Every pane is a rounded card with a header to split, zoom and close it",
                         "Panes without focus are washed out, so the one you type into stands out",
                         "Splits stay even until you drag a divider yourself, up to 32 panes a tab"],
        "survive_kicker": "Shells survive",
        "survive_title": "Quit. Reopen. Still running.",
        "survive_text": "A small helper keeps your shells running when Lyn quits, crashes or updates. Open Lyn again and "
                        "every pane is back with its output: vim, your dev server and the agent you left mid-sentence "
                        "are where they were.",
        "survive_points": ["Tabs, names, colours, splits and folders come back on their own",
                           "The last 4 MB of each shell's output is shown again",
                           "Updating Lyn restarts it without ending a single shell",
                           "Save a window as a workspace file and commit it with your project"],
        "fast_kicker": "Quick, and measured",
        "fast_title": "Written in Rust, drawn with Metal.",
        "fast_text": "Lyn reads your shell on its own thread, paints only what changed, and answers a program's "
                     "questions from the thread that read them. With Lyn, Ghostty and Rex taking turns on the same "
                     "Mac, these are the medians.",
        "stats": [("27 µs", "to answer a program's question to the terminal. Ghostty took 44 µs, Rex 47 µs."),
                  ("141 ms", "from launch to a shell that's ready for you to type."),
                  ("A tie", "printing 20,000 lines: all three within 3 ms of each other.")],
        "fast_link": "How it was measured, with the raw numbers",
        "look_kicker": "Light and dark",
        "look_title": "Programs set the colour.",
        "look_text": "Lyn follows your Mac between light and dark, or stays on the one you pick. A full-screen program "
                     "that paints its own background, like vim with a dark colour scheme, fills its whole card with "
                     "it, header and all.",
        "look_points": ["San Francisco for the interface, Menlo or any font you name for the terminal",
                        "Six quiet colours to mark a tab, and nothing else that shouts",
                        "Native Settings and a native menu bar with every command in it"],
        "keys_kicker": "Keyboard first",
        "keys_title": "Everything is a shortcut away.",
        "keys": [(["⌘", "T"], "New tab"), (["⌘", "D"], "Split right"), (["⌘", "⇧", "D"], "Split below"),
                 (["⌘", "⇧", "↩"], "Zoom a pane"), (["⌘", "P"], "Command palette"), (["⌘", "F"], "Search scrollback"),
                 (["⌘", "G"], "Git pane"), (["⌘", "⇧", "H"], "Command journal")],
        "more_kicker": "Also in there",
        "more_title": "The things a terminal should just do.",
        "more_points": ["Inline images and colour emoji, flags and 👩‍💻 included",
                        "The Kitty keyboard protocol, so Shift-Return reaches Claude Code",
                        "A command journal with each command's result and how long it took",
                        "A notification when a long command finishes in a pane you can't see",
                        "Search that finds matches across wrapped lines and all of the scrollback",
                        "More than one window; move a tab to a new one, shells and all",
                        "Drop files on the window to type their paths",
                        "Commands turn green as you type them, once zsh can run them",
                        "Bracketed paste, with a preview before a multi-line paste"],
        "private_kicker": "Privacy",
        "private_title": "No account. No telemetry. No network.",
        "private_text": "Lyn makes no network requests of its own. It asks GitHub for a newer version when you choose Check "
                        "for Updates, and at no other time, unless you let it fetch icons from your projects' websites. What "
                        "you type and what your programs print stays between you and them.",
        "private_facts": ["No account, no analytics, no web views",
                          "The command journal lives in memory and goes when the pane closes",
                          "The shell helper only answers a Lyn signed by Lyn's developer",
                          "Updates are checked against Lyn's signature and Gatekeeper before they're installed"],
        "private_link": "Read the privacy policy",
        "price_title": "A terminal, not a subscription.",
        "price_lines": ["Lyn is free, and open source.",
                        "No account, no paid tier, nothing held back for later. The code is MIT licensed on GitHub, "
                        "and everything in it is what runs on your Mac."],
        "selfware_title": "Made for one person. Yours to take apart.",
        "selfware_text": "Lyn started as Peter's own terminal, shaped around how he works, and was his everyday terminal "
                         "two hours after the first line. He calls it selfware. It's open source so you can build "
                         "yours from it: issues and pull requests are welcome, and a fork is welcome too.",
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
        "cta_title": "Quiet, quick, yours.",
        "cta_text": "Free · Open source · Nothing leaves your Mac.",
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


CSS = r"""
/* The light window's cool grey for the page; the icon's night blue and pale lightning for hero and panels. */
:root {
  color-scheme: light dark;
  --bg: #f3f5f8; --bg-soft: #e9edf2; --card: #fbfcfd; --ink: #18202e; --ink-2: #3b4555; --ink-3: #687284;
  --line: #d9dfe7; --accent: #2f5aa6; --accent-soft: #e2eaf7; --ok: #4f8a5b;
  --night: #1f2a3d; --night-2: #18212f; --night-line: #34425a; --bolt: #b6cff0; --night-ink: #c9d3e3;
  --key-top: #fdfdfe; --key-face: #eef1f5; --key-rim: rgba(24, 32, 46, .14); --key-side: #cfd5de; --key-ink: #263042;
  --shadow: 0 40px 90px -40px rgba(16, 24, 40, .55), 0 12px 30px -16px rgba(16, 24, 40, .35);
  --sans: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Helvetica Neue", "Segoe UI", Roboto, Arial, sans-serif;
  --display: -apple-system, BlinkMacSystemFont, "SF Pro Display", "Helvetica Neue", "Segoe UI", Roboto, Arial, sans-serif;
  --mono: ui-monospace, "SF Mono", SFMono-Regular, Menlo, Consolas, monospace;
}
@media (prefers-color-scheme: dark) {
  :root {
    --bg: #0f1520; --bg-soft: #141b28; --card: #19212f; --ink: #eef2f8; --ink-2: #c3cbd8; --ink-3: #8b96a9;
    --line: #253043; --accent: #9dbcf0; --accent-soft: #1e2a40; --ok: #8cc79a;
    --night: #19233a; --night-2: #121a2b; --night-line: #2e3b54;
    --key-top: #323d55; --key-face: #283247; --key-rim: rgba(255, 255, 255, .10); --key-side: #0b101b; --key-ink: #e1e7f0;
    --shadow: 0 40px 90px -36px rgba(0, 0, 0, .8), 0 12px 30px -16px rgba(0, 0, 0, .6);
  }
}
* { box-sizing: border-box; }
[hidden] { display: none !important; }
html { -webkit-text-size-adjust: 100%; scroll-behavior: smooth; scroll-padding-top: 84px; }
body { margin: 0; background: var(--bg); color: var(--ink-2); font: 18px/1.6 var(--sans); -webkit-font-smoothing: antialiased; }
img { display: block; max-width: 100%; height: auto; }
a { color: var(--accent); text-underline-offset: 3px; }
a:focus-visible, summary:focus-visible, button:focus-visible { outline: 3px solid var(--accent); outline-offset: 3px; border-radius: 8px; }
h1, h2, h3 { hyphens: auto; overflow-wrap: break-word; color: var(--ink); font-family: var(--display); font-weight: 700; letter-spacing: -.025em; text-wrap: balance; }
p { text-wrap: pretty; }
b { color: var(--ink); font-weight: 600; }
code { font: .92em/1.5 var(--mono); }
.wrap { width: min(1160px, 100% - 32px); margin: 0 auto; }
.ico { width: 22px; height: 22px; flex: none; }

/* Header */
.site-header { position: sticky; top: 0; z-index: 20; background: color-mix(in srgb, var(--bg) 82%, transparent);
  backdrop-filter: saturate(180%) blur(16px); -webkit-backdrop-filter: saturate(180%) blur(16px); border-bottom: 1px solid var(--line); }
.site-header .wrap { display: flex; align-items: center; gap: 28px; height: 64px; }
.logo { display: inline-flex; align-items: center; gap: 10px; color: var(--ink); text-decoration: none; font: 700 22px/1 var(--display); letter-spacing: -.02em; }
.logo img { width: 32px; height: 32px; }
.site-header nav { display: flex; gap: 26px; margin-left: auto; align-items: center; }
.site-header nav a { color: var(--ink); text-decoration: none; font-size: 15px; font-weight: 500; }
.site-header nav a:hover { color: var(--accent); }
.site-header nav .gh { display: inline-flex; align-items: center; gap: 6px; padding: 7px 14px; border-radius: 10px; background: var(--ink); color: var(--bg); }
.site-header nav .gh:hover { color: var(--bg); filter: brightness(1.2); }
.site-header nav .gh .ico { width: 17px; height: 17px; }
@media (max-width: 760px) { .site-header nav { gap: 16px; } .site-header nav a:not(.gh):not(:last-of-type) { display: none; } }
@media (max-width: 420px) { .site-header nav a:not(.gh) { display: none; } }

/* Buttons */
.btn { display: inline-flex; align-items: center; gap: 12px; min-height: 60px; padding: 10px 24px; border-radius: 16px; text-decoration: none;
  font: 600 18px/1.15 var(--sans); border: 1px solid transparent; text-align: left; }
.btn small { display: block; font-size: 14px; font-weight: 500; opacity: .75; margin-top: 2px; }
.btn.primary { background: var(--bolt); color: var(--night-2); }
.btn.primary:hover { filter: brightness(1.06); }
.btn.ghost { color: #fff; border-color: rgba(255, 255, 255, .22); background: rgba(255, 255, 255, .04); }
.btn.ghost:hover { background: rgba(255, 255, 255, .09); }
.btn.dark { background: var(--ink); color: var(--bg); }
.btn.dark:hover { filter: brightness(1.2); }
.btn.line { color: var(--ink); border-color: var(--line); background: var(--card); }
.btn.line:hover { border-color: var(--ink-3); }
.actions { display: flex; flex-wrap: wrap; gap: 14px; justify-content: center; }

/* The Homebrew command, typed at a prompt */
.cmd { display: inline-flex; align-items: center; gap: 14px; max-width: 100%; padding: 8px 8px 8px 18px; border-radius: 14px;
  font: 500 16px/1.4 var(--mono); text-align: left; }
.cmd code { font: inherit; overflow-wrap: anywhere; }
.cmd .prompt { color: var(--bolt); margin-right: 10px; }
.cmd button { flex: none; height: 36px; padding: 0 14px; border-radius: 9px; border: 0; cursor: pointer; font: 600 14px/1 var(--sans); }
.or { margin: 30px 0 10px; font-size: 15px; }

/* Hero: the icon's night, the window resting half on it */
.hero { position: relative; text-align: center; color: var(--night-ink); isolation: isolate;
  background: radial-gradient(1000px 560px at 50% -10%, #2d3c57, transparent 72%), var(--night); }
.hero { overflow: clip; }
.hero-shot { position: relative; }
.hero-shot::before { content: ""; position: absolute; z-index: -1; left: -50vw; right: -50vw; bottom: 0; height: 48%; background: var(--bg); }
.hero .wrap { padding-top: 76px; }
.hero-icon { width: 148px; height: 148px; margin: 0 auto 14px; filter: drop-shadow(0 22px 40px rgba(0, 0, 0, .45)); }
.eyebrow { margin: 0 0 6px; font: 600 15px/1.3 var(--mono); color: var(--bolt); letter-spacing: .02em; }
.hero h1 { margin: 0; color: #fff; font-size: clamp(88px, 14vw, 160px); line-height: .9; font-weight: 800; letter-spacing: -.05em; }
.promise { margin: 18px auto 0; color: var(--bolt); font: 600 clamp(28px, 4.2vw, 46px)/1.1 var(--display); letter-spacing: -.025em; }
.hero .lead { margin: 22px auto 34px; max-width: 34em; font-size: clamp(18px, 2vw, 21px); }
.hero .cmd { background: rgba(0, 0, 0, .28); border: 1px solid var(--night-line); color: #fff; }
.hero .cmd button { background: rgba(255, 255, 255, .1); color: #fff; }
.hero .cmd button:hover { background: rgba(255, 255, 255, .18); }
.requirements { margin: 18px 0 0; font-size: 15px; opacity: .8; }
.hero-shot { margin-top: 64px; }
@media (max-width: 760px) { .hero-shot { margin-top: 44px; } }
.hero-shot .shot { width: 100%; }

/* Screenshots: a Mac window on the page */
.shot { margin: 0; }
.shot picture, .shot img { display: block; width: 100%; }
.shot img { border-radius: 12px; box-shadow: var(--shadow); }

/* Sections */
.band { padding: 120px 0 0; }
.soft { background: var(--bg-soft); }
.soft.band { padding-bottom: 120px; }
.kicker { margin: 0 0 14px; color: var(--accent); font: 600 15px/1.3 var(--mono); letter-spacing: .01em; }
.kicker::before { content: "❯ "; opacity: .7; }
.feature { display: grid; gap: 64px; align-items: center; grid-template-columns: 1fr 1.35fr; }
.feature.reverse > .copy { order: 2; }
.feature h2, .split h2, .title { margin: 0 0 20px; font-size: clamp(36px, 4.6vw, 56px); line-height: 1.04; }
.feature p { margin: 0 0 16px; font-size: 19px; }
.points { list-style: none; padding: 0; margin: 26px 0 0; display: grid; gap: 12px; }
.points li { display: flex; gap: 12px; align-items: flex-start; color: var(--ink); font-size: 17px; line-height: 1.45; }
.points .ico { color: var(--ok); margin-top: 0; }
@media (max-width: 900px) {
  .band { padding-top: 88px; } .soft.band { padding-bottom: 88px; }
  .feature { grid-template-columns: 1fr; gap: 36px; }
  .feature.reverse > .copy { order: 0; }
}

/* A title on the left, its text on the right, across the full width */
.split { display: grid; grid-template-columns: 1fr 1fr; gap: 24px 64px; align-items: end; }
.split h2, .title { margin: 0; }
.split p { margin: 0; font-size: 19px; }
@media (max-width: 900px) { .split { grid-template-columns: 1fr; } }

/* Quick, and measured */
.stats { list-style: none; padding: 0; margin: 48px 0 0; display: grid; grid-template-columns: repeat(3, 1fr); gap: 20px; }
.stats li { background: var(--card); border: 1px solid var(--line); border-radius: 22px; padding: 28px 26px; }
.stats b { display: block; color: var(--ink); font: 700 clamp(44px, 5.4vw, 64px)/1 var(--display); letter-spacing: -.035em; margin-bottom: 12px; }
.stats span { font-size: 16px; line-height: 1.45; }
.more-link { display: inline-flex; align-items: center; gap: 8px; margin-top: 24px; font-weight: 600; text-decoration: none; }
.more-link .ico { width: 18px; height: 18px; }
@media (max-width: 760px) { .stats { grid-template-columns: 1fr; } }

/* Keycaps */
.keys { list-style: none; padding: 0; margin: 44px 0 0; display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 14px; }
.keys li { min-width: 0; overflow-wrap: anywhere; display: flex; flex-direction: column; align-items: flex-start; gap: 14px; padding: 20px; border-radius: 18px;
  background: var(--card); border: 1px solid var(--line); color: var(--ink); font-size: 16px; font-weight: 500; }
.keys .caps { display: inline-flex; gap: 6px; }
kbd { display: inline-grid; place-items: center; min-width: 40px; height: 40px; padding: 0 10px; border-radius: 9px;
  font: 500 18px/1 var(--sans); color: var(--key-ink); background: linear-gradient(var(--key-top), var(--key-face));
  box-shadow: inset 0 0 0 1px var(--key-rim), 0 3px 0 var(--key-side), 0 4px 10px -4px rgba(0, 0, 0, .3); }
@media (max-width: 900px) { .keys { grid-template-columns: repeat(2, minmax(0, 1fr)); } }

/* Also in there */
.grid3 { list-style: none; padding: 0; margin: 44px 0 0; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px 36px; }
.grid3 li { display: flex; gap: 12px; align-items: flex-start; color: var(--ink); font-size: 17px; line-height: 1.45;
  padding-top: 16px; border-top: 1px solid var(--line); }
.grid3 .ico { color: var(--ok); }
@media (max-width: 900px) { .grid3 { grid-template-columns: 1fr 1fr; } }
@media (max-width: 600px) { .grid3 { grid-template-columns: 1fr; } }

/* Privacy: the icon's night */
.panel { border-radius: 32px; background: radial-gradient(800px 420px at 0% 0%, #2d3c57, transparent 70%), var(--night);
  color: var(--night-ink); padding: clamp(32px, 6vw, 76px); display: grid; gap: 48px; grid-template-columns: 1.1fr 1fr; align-items: center; box-shadow: var(--shadow); }
.panel .kicker { color: var(--bolt); }
.panel h2 { color: #fff; margin: 0 0 18px; font-size: clamp(36px, 4.8vw, 56px); line-height: 1.04; }
.panel p { margin: 0 0 24px; font-size: 19px; }
.panel a { color: #fff; font-weight: 600; }
.facts { list-style: none; margin: 0; padding: 0; display: grid; gap: 12px; }
.facts li { display: flex; gap: 14px; align-items: flex-start; color: #fff; font-size: 17px; font-weight: 600; line-height: 1.4;
  background: rgba(255, 255, 255, .05); border: 1px solid rgba(255, 255, 255, .1); border-radius: 16px; padding: 16px 18px; }
.facts .ico { color: var(--bolt); }
@media (max-width: 900px) { .panel { grid-template-columns: 1fr; border-radius: 26px; } }

/* Free and open source (the rydop.theill.com structure: one headline, then the price and what it includes) */
.price { display: grid; grid-template-columns: 1fr 1fr; gap: 24px 64px; }
.price h2 { margin: 0; font-size: clamp(36px, 4.6vw, 56px); line-height: 1.04; }
.price p { margin: 0 0 14px; font-size: 19px; }
.price p:first-child { color: var(--ink); font: 600 clamp(24px, 2.6vw, 30px)/1.25 var(--display); letter-spacing: -.02em; }
.selfware { grid-column: 1 / -1; display: grid; grid-template-columns: 1fr auto; gap: 20px 48px; align-items: center; margin-top: 28px;
  padding: 32px 34px; border-radius: 24px; background: var(--card); border: 1px solid var(--line); }
.selfware h3 { margin: 0 0 8px; font-size: 26px; line-height: 1.2; }
.selfware p { margin: 0; font-size: 17px; }
@media (max-width: 900px) { .price, .selfware { grid-template-columns: 1fr; } }
.price > *, .split > *, .feature > *, .selfware > * { min-width: 0; }

/* FAQ */
.faq { margin: 40px 0 0; border-top: 1px solid var(--line); }
.faq details { border-bottom: 1px solid var(--line); }
.faq summary { list-style: none; cursor: pointer; display: flex; justify-content: space-between; gap: 20px; align-items: center; padding: 24px 0;
  color: var(--ink); font: 600 21px/1.3 var(--display); letter-spacing: -.01em; }
.faq summary::-webkit-details-marker { display: none; }
.faq summary::after { content: "+"; flex: none; width: 34px; height: 34px; border-radius: 50%; display: grid; place-items: center; font: 500 22px/1 var(--sans);
  color: var(--accent); background: var(--accent-soft); }
.faq details[open] summary::after { content: "−"; }
.faq details p { margin: -6px 0 26px; font-size: 18px; }
.faq-more { margin: 28px 0 0; font-size: 17px; }

/* Final call to action, on the night again */
.cta { margin-top: 120px; padding: 110px 0; text-align: center; color: var(--night-ink);
  background: radial-gradient(900px 480px at 50% 120%, #2d3c57, transparent 70%), var(--night); }
.cta img { width: 112px; height: 112px; margin: 0 auto 20px; filter: drop-shadow(0 18px 34px rgba(0, 0, 0, .45)); }
.cta h2 { margin: 0 0 10px; color: #fff; font-size: clamp(42px, 6vw, 72px); line-height: 1; font-weight: 800; letter-spacing: -.04em; }
.cta > .wrap > p { margin: 0 0 32px; font-size: 20px; }
.cta .cmd { background: rgba(0, 0, 0, .28); border: 1px solid var(--night-line); color: #fff; }
.cta .cmd button { background: rgba(255, 255, 255, .1); color: #fff; }

/* Text pages: as wide as the site */
.page { padding: 72px 0 110px; }
.prose h1 { margin: 0 0 18px; font-size: clamp(44px, 7vw, 72px); line-height: 1; font-weight: 800; letter-spacing: -.04em; }
.prose .lead { font-size: clamp(20px, 2.4vw, 24px); color: var(--ink); margin: 0 0 40px; line-height: 1.45; }
.prose h2 { margin: 52px 0 14px; font-size: 28px; line-height: 1.2; }
.prose p { margin: 0 0 16px; }
.prose p > code:only-child { display: block; padding: 14px 18px; border-radius: 12px; background: var(--card); border: 1px solid var(--line);
  color: var(--ink); overflow-x: auto; white-space: pre; }
.contacts { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; margin: 0 0 12px; }
.contact { display: flex; align-items: center; gap: 16px; background: var(--card); border: 1px solid var(--line); border-radius: 20px; padding: 22px 24px;
  color: var(--ink); text-decoration: none; font-weight: 600; }
.contact:hover { border-color: var(--ink-3); }
.contact .ico { width: 28px; height: 28px; color: var(--accent); }
.contact small { display: block; color: var(--ink-3); font-weight: 400; font-size: 15px; }
@media (max-width: 700px) { .contacts { grid-template-columns: 1fr; } }
.page-404 { text-align: center; }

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
@media (prefers-reduced-motion: reduce) { html { scroll-behavior: auto; } }

/* Japanese and Korean: system fonts with the glyphs, break at phrases/words, less negative tracking. */
:lang(ja) { --sans: -apple-system, BlinkMacSystemFont, "Hiragino Sans", "Hiragino Kaku Gothic ProN", "Yu Gothic", "Noto Sans JP", sans-serif;
  --display: var(--sans); word-break: auto-phrase; }
:lang(ko) { --sans: -apple-system, BlinkMacSystemFont, "Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans KR", sans-serif;
  --display: var(--sans); word-break: keep-all; }
:lang(ja) :is(h1, h2, h3, .promise), :lang(ko) :is(h1, h2, h3, .promise) { letter-spacing: -.01em; line-height: 1.3; }
:lang(ja) :is(h1, h2, h3) { overflow-wrap: anywhere; }
"""

COPY_JS = r"""
// Copy buttons next to the Homebrew command. Without JavaScript they stay hidden and the command is plain text.
document.querySelectorAll("[data-copy]").forEach((button) => {
  if (!navigator.clipboard) return;
  button.hidden = false;
  const label = button.textContent;
  button.addEventListener("click", () => {
    navigator.clipboard.writeText(button.dataset.copy).then(() => {
      button.textContent = button.dataset.done;
      setTimeout(() => { button.textContent = label; }, 1600);
    });
  });
});
"""


# ---------------------------------------------------------------------------------------------------------------
# Images
# ---------------------------------------------------------------------------------------------------------------

def file_hash(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()[:8]


def build_icons():
    img = Image.open(ICON).convert("RGBA")
    for size in (64, 224, 296):
        img.resize((size, size), Image.LANCZOS).save(OUT / "media" / f"icon-{size}.png", optimize=True)
    # Apple wants a full square on a solid background for the home screen.
    touch = Image.new("RGBA", (180, 180), (31, 42, 61, 255))
    touch.alpha_composite(img.resize((180, 180), Image.LANCZOS))
    touch.convert("RGB").save(OUT / "apple-touch-icon.png", optimize=True)
    return img


SHOT_CACHE = {}


def screenshot(stem, widths):
    """WebP srcset and a PNG fallback for release/launch/shots/<stem>.png, transparent corners kept."""
    if stem in SHOT_CACHE:
        return SHOT_CACHE[stem]
    src = SHOTS / f"{stem}.png"
    tag = file_hash(src)
    img = Image.open(src).convert("RGBA")
    srcset = []
    for w in widths:
        h = round(img.height * w / img.width)
        name = f"{stem}-{tag}-{w}.webp"
        img.resize((w, h), Image.LANCZOS).save(OUT / "media" / name, "WEBP", quality=84, method=6)
        srcset.append(f"/media/{name} {w}w")
    fb_w = widths[0]
    fb_h = round(img.height * fb_w / img.width)
    fallback = f"{stem}-{tag}-{fb_w}.png"
    img.resize((fb_w, fb_h), Image.LANCZOS).save(OUT / "media" / fallback, optimize=True)
    SHOT_CACHE[stem] = (", ".join(srcset), f"/media/{fallback}", fb_w, fb_h)
    return SHOT_CACHE[stem]


def figure(t, stem, sizes, widths, eager=False, dark=None):
    """A screenshot; `dark` is a second capture shown when the visitor's Mac is in dark mode."""
    srcset, fallback, w, h = screenshot(stem, widths)
    dark_source = ""
    if dark:
        dark_srcset = screenshot(dark, widths)[0]
        dark_source = f'<source type="image/webp" media="(prefers-color-scheme: dark)" srcset="{dark_srcset}" sizes="{sizes}">'
    loading = 'fetchpriority="high"' if eager else 'loading="lazy" decoding="async"'
    alt = html.escape(t["shot_alt"][stem])
    return (f'<figure class="shot"><picture>{dark_source}<source type="image/webp" srcset="{srcset}" sizes="{sizes}">'
            f'<img src="{fallback}" width="{w}" height="{h}" alt="{alt}" {loading}></picture></figure>')


def system_font(paths, size, weight=None):
    for p in paths:
        if Path(p).exists():
            try:
                f = ImageFont.truetype(p, size)
            except OSError:
                continue
            if weight:
                try:
                    f.set_variation_by_name(weight)
                except (OSError, ValueError):
                    pass
            return f
    return ImageFont.load_default()


SANS = ["/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/Helvetica.ttc"]
# San Francisco has no Japanese or Korean glyphs.
CJK = {"ja": ["/System/Library/Fonts/ヒラギノ角ゴシック W6.ttc"], "ko": ["/System/Library/Fonts/AppleSDGothicNeo.ttc"]}


def build_og(t, icon_img):
    """1200×630 share image: the icon's night, the icon, the name and the promise, the dark window resting right."""
    W, H = 1200, 630
    img = Image.new("RGB", (W, H), (31, 42, 61))
    glow = Image.new("L", (W, H), 0)
    ImageDraw.Draw(glow).ellipse((-300, -380, 700, 380), fill=60)
    img.paste(Image.new("RGB", (W, H), (60, 80, 112)), (0, 0), glow.resize((W // 8, H // 8)).resize((W, H), Image.BILINEAR))
    shot = Image.open(SHOTS / "hero-dark.png").convert("RGBA")
    shot = shot.resize((760, round(shot.height * 760 / shot.width)), Image.LANCZOS)
    img.paste(shot, (560, 150), shot)
    small = icon_img.resize((150, 150), Image.LANCZOS)
    img.paste(small, (60, 88), small)
    draw = ImageDraw.Draw(img)
    draw.text((66, 256), "Lyn", font=system_font(SANS, 132, "Heavy"), fill=(255, 255, 255))
    y = 430
    size = 40 if max(len(line) for line in t["og_lines"]) <= 24 else 34
    font = system_font(CJK[t["lang"]], size) if t["lang"] in CJK else system_font(SANS, size, "Semibold")
    for line in t["og_lines"]:
        draw.text((70, y), line, font=font, fill=(182, 207, 240))
        y += size + 12
    img.save(OUT / "media" / f"og-{t['lang']}.png", optimize=True)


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
{robots}<meta name="color-scheme" content="light dark">
<meta name="theme-color" content="#f3f5f8" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#0f1520" media="(prefers-color-scheme: dark)">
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
{head_extra}</head>
<body class="{body_class}">
<header class="site-header"><div class="wrap">
  <a class="logo" href="{home_url}"><img src="/media/icon-64.png" width="32" height="32" alt="">Lyn</a>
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


def points(items, cls="points"):
    return f'<ul class="{cls}">' + "".join(f"<li>{icon('check')}<span>{esc(p)}</span></li>" for p in items) + "</ul>"


def keys_list(keys):
    rows = ""
    for caps, label in keys:
        rows += (f'<li><span class="caps">{"".join(f"<kbd>{esc(c)}</kbd>" for c in caps)}</span>'
                 f'<span>{esc(label)}</span></li>')
    return f'<ul class="keys">{rows}</ul>'


def get_lyn(t):
    """Download and source buttons, then the Homebrew command with its copy button."""
    return f"""<div class="actions">
      <a class="btn primary" href="{DOWNLOAD_URL}">{icon('download')}<span>{esc(t['download'])}<small>{esc(t['download_sub'].format(version=VERSION))}</small></span></a>
      <a class="btn ghost" href="{REPO}">{icon('code')}<span>{esc(t['source'])}<small>{esc(t['source_sub'])}</small></span></a>
    </div>
    <p class="or">{esc(t['or_brew'])}</p>
    <div class="cmd"><code><span class="prompt" aria-hidden="true">❯</span>{esc(BREW)}</code><button type="button" data-copy="{esc(BREW)}" data-done="{esc(t['copied'])}" hidden>{esc(t['copy'])}</button></div>"""


def home(t, assets):
    lang = t["lang"]
    features_id, privacy_id, faq_id = (href[1:] for href, _ in t["nav"])
    facts = "".join(f"<li>{icon('check')}<span>{esc(f)}</span></li>" for f in t["private_facts"])
    stats = "".join(f"<li><b>{esc(n)}</b><span>{esc(s)}</span></li>" for n, s in t["stats"])
    faq = "".join(f"<details><summary>{esc(q)}</summary><p>{esc(a)}</p></details>" for q, a in t["faq"])
    fs, fw = "(max-width: 900px) calc(100vw - 32px), 660px", [720, 1320, 1800]
    hero = figure(t, "hero-light", "(max-width: 1192px) calc(100vw - 32px), 1160px", [960, 1600, 2360], eager=True,
                  dark="hero-dark")
    body = f"""<section class="hero">
  <div class="wrap">
    <img class="hero-icon" src="/media/icon-296.png" width="148" height="148" alt="">
    <p class="eyebrow">{esc(t['eyebrow'])}</p>
    <h1>Lyn</h1>
    <p class="promise">{esc(t['promise'])}</p>
    <p class="lead">{esc(t['lead'])}</p>
    {get_lyn(t)}
    <p class="requirements">{esc(t['requirements'])}</p>
    <div class="hero-shot">{hero}</div>
  </div>
</section>
<div id="{features_id}">
<section class="band"><div class="wrap feature">
  <div class="copy"><p class="kicker">{esc(t['icons_kicker'])}</p><h2>{esc(t['icons_title'])}</h2>
    <p>{esc(t['icons_text'])}</p>{points(t['icons_points'])}</div>
  {figure(t, "agents", fs, fw)}
</div></section>
<section class="band"><div class="wrap feature reverse">
  <div class="copy"><p class="kicker">{esc(t['survive_kicker'])}</p><h2>{esc(t['survive_title'])}</h2>
    <p>{esc(t['survive_text'])}</p>{points(t['survive_points'])}</div>
  {figure(t, "quit", fs, fw)}
</div></section>
<section class="band"><div class="wrap">
  <p class="kicker">{esc(t['fast_kicker'])}</p>
  <div class="split"><h2>{esc(t['fast_title'])}</h2><p>{esc(t['fast_text'])}</p></div>
  <ul class="stats">{stats}</ul>
  <a class="more-link" href="{REPO}/blob/main/docs/PERFORMANCE.md">{esc(t['fast_link'])}{icon('arrow')}</a>
</div></section>
<section class="band"><div class="wrap feature">
  <div class="copy"><p class="kicker">{esc(t['look_kicker'])}</p><h2>{esc(t['look_title'])}</h2>
    <p>{esc(t['look_text'])}</p>{points(t['look_points'])}</div>
  {figure(t, "hero-dark", fs, fw)}
</div></section>
<section class="band"><div class="wrap">
  <p class="kicker">{esc(t['keys_kicker'])}</p>
  <h2 class="title">{esc(t['keys_title'])}</h2>
  {keys_list(t['keys'])}
</div></section>
<section class="band"><div class="wrap">
  <p class="kicker">{esc(t['more_kicker'])}</p>
  <h2 class="title">{esc(t['more_title'])}</h2>
  {points(t['more_points'], "grid3")}
</div></section>
</div>
<section class="band" id="{privacy_id}"><div class="wrap"><div class="panel">
  <div><p class="kicker">{esc(t['private_kicker'])}</p><h2>{esc(t['private_title'])}</h2><p>{esc(t['private_text'])}</p>
    <a href="{url_for(lang, '/privacy')}">{esc(t['private_link'])} →</a></div>
  <ul class="facts">{facts}</ul>
</div></div></section>
<section class="band"><div class="wrap price">
  <h2>{esc(t['price_title'])}</h2>
  <div>{"".join(f"<p>{esc(p)}</p>" for p in t['price_lines'])}</div>
  <div class="selfware"><div><h3>{esc(t['selfware_title'])}</h3><p>{esc(t['selfware_text'])}</p></div>
    <a class="btn dark" href="{REPO}">{icon('code')}<span>{esc(t['source'])}<small>{esc(t['source_sub'])}</small></span></a></div>
</div></section>
<section class="band" id="{faq_id}"><div class="wrap">
  <h2 class="title">{esc(t['faq_title'])}</h2>
  <div class="faq">{faq}</div>
  <p class="faq-more">{t['faq_more'].replace('href="/support"', f'href="{url_for(lang, "/support")}"')}</p>
</div></section>
<section class="cta"><div class="wrap">
  <img src="/media/icon-224.png" width="112" height="112" alt="">
  <h2>{esc(t['cta_title'])}</h2>
  <p>{esc(t['cta_text'])}</p>
  {get_lyn(t)}
  <p class="requirements">{esc(t['requirements'])}</p>
</div></section>"""
    return page(t, t["title"], t["description"], body, "/", assets, "home", head_extra=app_jsonld(t))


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
    body = (f'<section class="page"><div class="wrap prose"><h1>{esc(t["privacy_title"])}</h1>'
            f'<p class="lead">{esc(t["privacy_lead"])}</p>{sections}</div></section>')
    return page(t, t["privacy_seo_title"], t["privacy_seo_description"], body, "/privacy", assets)


def support(t, assets):
    faq = "".join(f"<h2>{esc(q)}</h2>" + "".join(f"<p>{p}</p>" for p in ps) for q, ps in t["support_faq"])
    contacts = (f'<div class="contacts"><a class="contact" href="{REPO}/issues">{icon("issue")}'
                f'<span>github.com/theill/lyn/issues<small>{esc(t["contact_issues"])}</small></span></a>'
                f'<a class="contact" href="mailto:{SUPPORT_MAIL}">{icon("mail")}'
                f'<span>{SUPPORT_MAIL}<small>{esc(t["contact_mail"])}</small></span></a></div>')
    body = (f'<section class="page"><div class="wrap prose"><h1>{esc(t["support_title"])}</h1>'
            f'<p class="lead">{t["support_lead"]}</p>{contacts}{faq}</div></section>')
    return page(t, t["support_seo_title"], t["support_seo_description"], body, "/support", assets)


def not_found(assets):
    en = TEXT["en"]
    body = (f'<section class="page page-404"><div class="wrap prose"><h1>{en["notfound_title"]}</h1>'
            f'<p class="lead">{en["notfound_text"]}</p><div class="actions"><a class="btn dark" href="/">'
            f'{en["notfound_home"]}</a></div></div></section>')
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
    assets = {"css": asset("site", "css", CSS), "js": asset("copy", "js", COPY_JS)}

    icon_img = build_icons()
    for t in (TEXT[code] for code in LANGS):
        base = OUT / t["prefix"].strip("/")
        write(base / "index.html", home(t, assets))
        write(base / "privacy.html", privacy(t, assets))
        write(base / "support.html", support(t, assets))
        build_og(t, icon_img)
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
