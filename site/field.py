"""The "kornmod" design for lyn.theill.com: a barley field at dusk with lightning too far away to hear.

build_website.py calls it for every page. The front page's English text is TEXT_EN; the other languages have the same keys
under "field" in site/website_i18n/<lang>.py. The painted layers come from site/field/paint.py, the two window captures are site/field/window-*.png,
and the program icons are read from native/ProgramIcons.swift, so they are the ones the app ships.

The site's Content-Security-Policy allows no inline styles or scripts: everything is a class here or in CSS below.
"""
import hashlib
import html
import json
import re
import shutil
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent / "field"
ROOT = HERE.parent.parent

# Sixty of the built-in icons, the first ones the best known.
SHOWN = ("claude vim git node python rust docker zsh ruby go postgresql npm swift vite redis neovim cargo bun github "
         "typescript rails terraform deno htop tmux fish ripgrep sqlite nginx php elixir zig helix emacs jq fzf "
         "cloudflare aws pnpm uv julia haskell scala lua gleam nix stripe supabase kubernetes homebrew ssh starship "
         "gemini codex java cmake curl erlang flutter mongodb").split()

TEXT_EN = {
    "title_lines": ["Lightning without", "the thunder."],
    "lead": "Lyn is a terminal for the Mac. It answers in 27 microseconds, keeps your shells running when it quits, "
            "and stays quiet about both.",
    "download": "Download for Mac", "brew": "Copy Homebrew command", "brew_done": "Copied the command",
    "quit": "Quit Lyn", "open": "Open Lyn",
    "closed": "Lyn has quit. All three shells are still running, and the dev server keeps answering.",
    "closed_one": "Lyn has quit. All three shells are still running, and the dev server has answered 1 more request.",
    "closed_many": "Lyn has quit. All three shells are still running, and the dev server has answered {n} more requests.",
    "word": "Danish has an old word for this sky. Kornmod is summer lightning too far away to hear, seen over the grain "
            "in late August. Lyn is the word for the lightning itself.",
    "survive_title": "Quit. Reopen. Still running.",
    "survive": ["A small helper keeps your shells alive when Lyn quits, crashes or updates. Open Lyn within ten minutes "
                "and every pane is back with its output: vim, the dev server, the agent you left mid-sentence.",
                "Tabs, names, colours, splits and folders come back too. Save a window as a workspace file and commit "
                "it with your project."],
    "icons_title": "See what runs where",
    "icons_text": "Every tab and pane wears the icon of the program inside it. Split a tab and it fans out one card per "
                  "pane. These are {shown} of the {total} icons built in; at a prompt, Lyn uses your project’s own.",
    "icons_label": "Type a command, or pick an icon",
    "fast_title": "Answered before the sound has moved a centimetre",
    "fast_text": "Programs ask the terminal questions all day: where is the cursor, which colour is this. Lyn answers in "
                 "27 microseconds. In that time, thunder travels 9 millimetres. Here is how far it gets while each "
                 "terminal thinks.",
    "fast_chart": "Distance sound travels before each terminal answers",
    "fast_bars": [("Lyn, 27 µs", "9 mm"), ("Ghostty, 44 µs", "15 mm"), ("Rex, 47 µs", "16 mm")],
    "fast_notes": ["From launch to a shell that’s ready for you to type takes 141 milliseconds.",
                   "Printing 20,000 lines is a tie. All three finish within 3 milliseconds of each other.",
                   "Medians, with the three taking turns on the same Mac."],
    "fast_link": "See how it was measured",
    "look_title": ["Dark at dusk,", "light by morning"],
    "look_text": "Lyn follows your Mac between light and dark, or stays on the one you pick.",
    "look_drag": "Drag across the field.", "look_label": "Compare dark and light appearance",
    "look_light": "Lyn in its light appearance: git history, vim and a test run in three panes",
    "look_dark": "The same Lyn window in its dark appearance",
    "sync_title": "Type once, run it in every pane",
    "sync_text": "Press ⌘⇧I and what you type goes to every pane in the tab, until you press it again. Try it: click a "
                 "pane and type.",
    "synced": "Synced", "sync_label": "Command for {folder}",
    "more": [("Get a second opinion", "⌘⇧E takes the answer in one pane and puts it to the agent in another, asking "
                                      "whether it’s right."),
             ("Pick panes up and move them", "Drag a pane by its header to swap it with another, dock it on one side, or "
                                             "give it a whole column.")],
    "just_title": "What a terminal should just do",
    "just": ["Show images and colour emoji inline, flags included",
             "Pass Shift-Return through to Claude Code, over the Kitty keyboard protocol",
             "Keep a journal of each command, its result and how long it took",
             "Tell you when a long command finishes in a pane you can’t see",
             "Search all of the scrollback, across wrapped lines",
             "Turn a command green as you type it, once zsh can run it",
             "Preview several lines before it pastes them",
             "Speak twelve languages, Danish among them"],
    "keys_title": "All from the keyboard",
    "keys": [("⌘ T", "New tab"), ("⌘ D", "Split right"), ("⌘ ⇧ D", "Split below"), ("⌘ ⇧ ↩", "Zoom a pane"),
             ("⌘ P", "Command palette"), ("⌘ F", "Search"), ("⌘ G", "Git pane"), ("⌘ ⇧ H", "Command journal")],
    "private_title": ["Nothing leaves", "your Mac"],
    "private": ["There’s no account, no telemetry and no web view. Lyn goes online when you check for updates, and "
                "otherwise only if you let it fetch icons from your projects’ websites.",
                "Lyn is free and MIT licensed, with no paid tier. Peter Theill made it in Denmark as his own terminal, "
                "and the source is there for you to make yours."],
    "private_link": "Read the privacy policy",
    "end_title": ["Quiet, quick,", "yours"], "end_note": "Version {version}, free, for macOS 12 or later",
}


# ---------------------------------------------------------------------------------------------------------------
# Icons
# ---------------------------------------------------------------------------------------------------------------

def program_icons():
    source = (ROOT / "native" / "ProgramIcons.swift").read_text(encoding="utf-8")
    badges = {}
    for name, bg, layers in re.findall(r'^    "([^"]+)": ProgramBadge\(bg: 0x([0-9A-Fa-f]{6}), layers: \[(.*)\]\),?$', source, re.M):
        badges[name] = (f"#{bg}", [(f"#{c}", d) for c, d in re.findall(r'\(0x([0-9A-Fa-f]{6}), "([^"]*)"\)', layers)])
    aliases = dict(re.findall(r'^    "([^"]+)": "([^"]+)",$', source, re.M))
    missing = [n for n in SHOWN if n not in badges]
    if missing:
        raise SystemExit(f"field: no such program icons: {', '.join(missing)}")
    return badges, {a: n for a, n in aliases.items() if n in SHOWN}


def tile(badges, name, cls="tile-svg"):
    """The app's tile: a rounded card a little wider than tall, with the mark in the middle."""
    bg, layers = badges[name]
    marks = "".join(f'<path fill="{c}" d="{d}"/>' for c, d in layers)
    return (f'<svg class="{cls}" viewBox="0 0 46 40" aria-hidden="true"><rect width="46" height="40" rx="11" fill="{bg}"/>'
            f'<g transform="translate(11 8)">{marks}</g></svg>')


# ---------------------------------------------------------------------------------------------------------------
# Pictures
# ---------------------------------------------------------------------------------------------------------------

class Media:
    """Copies the painted layers and captures into the site, with a content hash in each name."""

    def __init__(self, out):
        self.out, self.done = out / "media", {}

    def file(self, path):
        if path not in self.done:
            tag = hashlib.sha256(path.read_bytes()).hexdigest()[:8]
            stem, width = path.stem.rsplit("-", 1)
            name = f"{stem}-{tag}-{width}{path.suffix}"
            shutil.copyfile(path, self.out / name)
            self.done[path] = f"/media/{name}"
        return self.done[path]

    def layer(self, name, wide, cls="", first=False):
        """A full-bleed layer of the scene; every layer has the same size and crop, so they stay in register."""
        rows = ""
        for ext in ("avif", "webp"):
            rows += f'<source media="(max-width: 760px)" type="image/{ext}" srcset="{self.file(HERE / "media" / f"{name}-1200.{ext}")}">'
            rows += f'<source type="image/{ext}" srcset="{self.file(HERE / "media" / f"{name}-{wide}.{ext}")}">'
        loading = 'fetchpriority="high"' if first else 'decoding="async"' if first is None else 'loading="lazy" decoding="async"'
        return (f'<picture>{rows}<img class="layer {cls}" src="{self.file(HERE / "media" / f"{name}-1200.webp")}" '
                f'width="{wide}" height="{round(wide * 2 / 3)}" alt="" {loading}></picture>')

    def window(self, name, alt):
        key = ("window", name)
        if key not in self.done:
            source = HERE / f"window-{name}.png"
            tag = hashlib.sha256(source.read_bytes()).hexdigest()[:8]
            image, sets = Image.open(source).convert("RGBA"), []
            for width in (900, 1800):
                file = f"window-{name}-{tag}-{width}.webp"
                image.resize((width, round(image.height * width / image.width)), Image.LANCZOS).save(
                    self.out / file, "WEBP", quality=84, method=6)
                sets.append(f"/media/{file}")
            self.done[key] = sets
        small, large = self.done[key]
        return (f'<img class="capture" src="{small}" srcset="{small} 900w, {large} 1800w" sizes="(max-width: 760px) 92vw, min(62vw, 900px)" '
                f'width="900" height="580" alt="{html.escape(alt)}" loading="lazy" decoding="async">')


def fonts(out):
    (out / "fonts").mkdir(parents=True, exist_ok=True)
    for name in ("ysabeau-latin.woff2", "ysabeau-latin-ext.woff2", "OFL.txt"):
        shutil.copyfile(HERE / "fonts" / name, out / "fonts" / name)


CJK = {"ja": ("/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc", 84), "ko": ("/System/Library/Fonts/AppleSDGothicNeo.ttc", 92)}


def share_image(t, out, icon):
    """1200×630 share image: the field at dusk with its lightning, the icon and the headline."""
    f = t["field"]
    scene = Image.open(HERE / "media" / "dusk-2400.webp").convert("RGB")
    flash = Image.open(HERE / "media" / "flash0-1200.webp").convert("RGB").resize(scene.size)
    from PIL import ImageChops
    scene = ImageChops.screen(scene, flash)
    for name in ("dusk-front0-2000.webp", "dusk-front1-2000.webp"):
        front = Image.open(HERE / "media" / name).convert("RGBA").resize(scene.size, Image.LANCZOS)
        scene.paste(front, (0, 0), front)
    scene = scene.crop((0, 60, 2400, 1320)).resize((1200, 630), Image.LANCZOS)
    small = icon.resize((76, 76), Image.LANCZOS)
    # Evening from the left, so the words stand clear of the cloud.
    shade = Image.linear_gradient("L").rotate(90).resize((1200, 630)).point(lambda v: int(v * .62))
    scene.paste(Image.new("RGB", scene.size, (13, 26, 43)), (0, 0), shade)
    scene.paste(small, (64, 52), small)
    if t["lang"] in CJK:
        font, tighter = ImageFont.truetype(*CJK[t["lang"]]), 0
    else:
        font, tighter = ImageFont.truetype(str(HERE / "fonts" / "ysabeau-latin.ttf"), 96), 3.4
        font.set_variation_by_axes([450])
    draw = ImageDraw.Draw(scene)
    for i, line in enumerate(f["title_lines"]):
        x = 64.0
        for letter in line:  # set a little tighter than the font, as on the page
            draw.text((x, 150 + i * 94), letter, font=font, fill=(255, 255, 255))
            x += font.getlength(letter) - tighter
    scene.save(out / "media" / f"og-{t['lang']}.png", optimize=True)


# ---------------------------------------------------------------------------------------------------------------
# Pages
# ---------------------------------------------------------------------------------------------------------------

LOG = [("/field/3", 3), ("/barley.css", 4), ("/field", 5), ("/main.ts", 6), ("/api/wind", 7), ("/api/rain", 2),
       ("/", 3), ("/field/3", 4), ("/barley.css", 5)]


def esc(s):
    return html.escape(s, quote=False)


def combos(s):
    """Text with its keyboard shortcuts in the interface font, which has the ⇧ that some languages' fonts lack."""
    return re.sub(r"[⌘⇧⌥⌃]+[A-Z]", lambda m: f'<span class="combo">{m[0]}</span>', esc(s))


def lines(parts):
    return "<br>".join(esc(p) for p in parts)


def head(lang):
    """Japanese and Korean use the Mac's own fonts, so only the other languages wait for ours."""
    if lang in CJK:
        return ""
    return '<link rel="preload" href="/fonts/ysabeau-latin.woff2" as="font" type="font/woff2" crossorigin>\n'


def terminal(f, badges):
    """The window standing in the barley. A drawing of Lyn with made-up output; the captures further down are real."""
    log = "".join(f'<li><time>14:02:{7 + round(i * 1.3):02d}</time>  GET {p:<11}  <i>200</i>  {ms} ms</li>' for i, (p, ms) in enumerate(LOG))
    return f"""<div class="stand">
      <div class="win" id="win">
        <div class="bar"><span class="lights" aria-hidden="true"><i></i><i></i><i></i></span>
          <span class="tab on">{tile(badges, "vite")}<i class="dot rose"></i>field</span><span class="tab"><i class="dot sage"></i>notes</span>
          <button class="pill small" type="button" id="quit" hidden>{esc(f['quit'])}</button></div>
        <div class="panes">
          <div class="pane on"><p class="who">{tile(badges, "vite")}vite <span>~/code/field</span></p>
            <pre><b>~/code/field</b> <i>❯</i> npm run dev
<i>ready on localhost:5173</i></pre><ol id="log">{log}</ol></div>
          <div class="stack">
            <div class="pane"><p class="who">{tile(badges, "claude")}Claude Code</p>
              <p>❯ why does the socket test hang?</p><p>The host closes the pipe before the last read. I’m moving the close to after the drain.</p></div>
            <div class="pane"><p class="who">{tile(badges, "zsh")}zsh</p><pre>~/code/lyn ❯ cargo test
test result: <i>ok</i>. 11 passed</pre></div>
          </div>
        </div>
      </div>
      <div class="gone" id="gone" hidden><p role="status" id="gone-text" data-none="{html.escape(f['closed'])}" data-one="{html.escape(f['closed_one'])}" data-many="{html.escape(f['closed_many'])}"></p>
        <button class="pill" type="button" id="open">{esc(f['open'])}</button></div>
    </div>"""


def home(t, c, media):
    f = t["field"]
    badges, aliases = program_icons()
    features_id, privacy_id, faq_id = (href[1:] for href, _ in t["nav"])
    icons = "".join(f'<li><button type="button" data-icon="{n}" aria-label="{n}" title="{n}">{tile(badges, n)}</button></li>' for n in SHOWN)
    stack = "".join(tile(badges, n, f"card card{i}") for i, n in enumerate(("claude", "vite", "git")))
    bars = "".join(f'<li class="b{i}"><p><span>{esc(a)}</span><span>{esc(b)}</span></p></li>' for i, (a, b) in enumerate(f["fast_bars"]))
    notes = "".join(f"<p>{esc(n)}</p>" for n in f["fast_notes"][:-1])
    notes += f'<p>{esc(f["fast_notes"][-1])} <a href="{c["repo"]}/blob/main/docs/PERFORMANCE.md">{esc(f["fast_link"])}</a></p>'
    panes = "".join(f"""<label class="pane sync"><span class="who">{tile(badges, "zsh")}zsh <span>{d}</span><em>{esc(f['synced'])}</em></span>
        <span class="past">❯ git status</span><span class="line"><i aria-hidden="true">❯</i><input aria-label="{html.escape(f['sync_label'].format(folder=d))}" value="git pull" autocomplete="off" autocapitalize="off" spellcheck="false"></span></label>"""
                    for d in ("~/code/api", "~/code/web", "~/code/docs"))
    keys = "".join(f'<dt>{"".join(f"<kbd>{k}</kbd>" for k in caps.split())}</dt><dd>{esc(does)}</dd>' for caps, does in f["keys"])
    faq = "".join(f'<details{" open" if i == 0 else ""}><summary>{curly(esc(q))}</summary><p>{curly(esc(a))}</p></details>' for i, (q, a) in enumerate(t["faq"]))
    support = t["faq_more"].replace('href="/support"', f'href="{c["url_for"](t["lang"], "/support")}"')
    night = (media.layer("dusk", 2400) + media.layer("flash0", 1200, "flash still") + '<div class="scene-window">'
             + media.window("dark", f["look_dark"]) + "</div>" + media.layer("dusk-front0", 2000) + media.layer("dusk-front1", 2000))
    return f"""<section class="hero sky" data-weather>
  {media.layer("dusk", 2400, first=True)}{media.layer("flash0", 1200, "flash f0", None)}{media.layer("flash1", 1200, "flash f1", None)}{media.layer("flash2", 1200, "flash f2", None)}
  <div class="wrap hero-text">
    <h1>{lines(f['title_lines'])}</h1>
    <div class="intro"><p>{esc(f['lead'])}</p>
      <div class="actions"><a class="pill" href="{c['download']}">{esc(f['download'])}</a><button class="pill ghost" type="button" data-copy="{c['brew']}" data-done="{html.escape(f['brew_done'])}" hidden>{esc(f['brew'])}</button></div></div>
    {terminal(f, badges)}
  </div>
  {media.layer("dusk-front0", 2000, "front sway0", None)}{media.layer("dusk-front1", 2000, "front sway1", None)}
</section>
<section class="soil"><div class="wrap cols">
  <p class="word">{esc(f['word'])}</p>
  <div><h2>{esc(f['survive_title'])}</h2>{"".join(f"<p>{esc(p)}</p>" for p in f['survive'])}</div>
</div></section>
<section class="mist" id="{features_id}"><div class="wrap cols icons">
  <div><h2 class="big">{esc(f['icons_title'])}</h2><p>{esc(f['icons_text'].format(shown=len(SHOWN), total=len(badges)))}</p>
    <div id="try" hidden><label for="cmd">{esc(f['icons_label'])}</label>
      <div class="cmd"><i aria-hidden="true">❯</i><input id="cmd" value="claude" autocomplete="off" autocapitalize="off" spellcheck="false"></div></div>
    <p class="big-tab"><span id="stack">{stack}</span><span id="tab-name" role="status">claude</span></p></div>
  <ul class="tiles" data-aliases="{html.escape(json.dumps(aliases, separators=(",", ":")))}">{icons}</ul>
</div></section>
<section class="day"><div class="wrap">
  <h2 class="big">{esc(f['fast_title'])}</h2><p class="narrow">{esc(f['fast_text'])}</p>
  <ul class="bars" aria-label="{html.escape(f['fast_chart'])}">{bars}</ul>
  <div class="cols three">{notes}</div>
</div></section>
<section class="compare sky" id="compare">
  {media.layer("morning", 2400)}<div class="scene-window">{media.window("light", f['look_light'])}</div>{media.layer("morning-front", 2000)}
  <div class="night">{night}</div>
  <div class="wrap compare-text"><h2 class="big">{lines(f['look_title'])}</h2><p>{esc(f['look_text'])} <span data-js hidden>{esc(f['look_drag'])}</span></p></div>
  <input type="range" min="0" max="100" value="50" aria-label="{html.escape(f['look_label'])}" hidden>
  <span class="edge" aria-hidden="true"></span><span class="knob" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M9 6l-6 6 6 6M15 6l6 6-6 6"/></svg></span>
</section>
<section class="night-band"><div class="wrap">
  <div class="cols end"><h2 class="big">{esc(f['sync_title'])}</h2><p>{combos(f['sync_text'])}</p></div>
  <div class="sync-panes" id="sync">{panes}</div>
  <div class="cols two">{"".join(f"<div><h3>{esc(h)}</h3><p>{combos(p)}</p></div>" for h, p in f['more'])}</div>
</div></section>
<section class="mist"><div class="wrap cols">
  <div><h2 class="mid">{esc(f['just_title'])}</h2><ul class="just">{"".join(f"<li>{esc(x)}</li>" for x in f['just'])}</ul></div>
  <div><h2 class="mid">{esc(f['keys_title'])}</h2><dl class="keys">{keys}</dl></div>
</div></section>
<section class="straw" id="{privacy_id}"><div class="wrap">
  <h2>{lines(f['private_title'])}</h2>
  <div class="cols two"><p>{esc(f['private'][0])} <a href="{c['url_for'](t['lang'], '/privacy')}">{esc(f['private_link'])}</a></p><p>{esc(f['private'][1])}</p></div>
</div></section>
<section class="mist" id="{faq_id}"><div class="wrap cols questions">
  <h2 class="big">{esc(t['faq_title'])}</h2><div>{faq}<p class="faq-more">{support}</p></div>
</div></section>
<section class="closing sky" data-weather>
  {media.layer("dusk", 2400)}{media.layer("flash0", 1200, "flash f1")}{media.layer("dusk-front0", 2000, "front")}{media.layer("dusk-front1", 2000, "front sway1")}
  <div class="wrap"><h2>{lines(f['end_title'])}</h2><p class="last"><a class="pill" href="{c['download']}">{esc(f['download'])}</a><span>{esc(f['end_note'].format(version=c['version']))}</span></p></div>
</section>"""


def curly(markup):
    """Typographic apostrophes in the text, not in tags or code."""
    parts = re.split(r"(<code>.*?</code>|<[^>]+>)", markup)
    return "".join(p if i % 2 else p.replace("&#x27;", "’").replace("'", "’") for i, p in enumerate(parts))


def text_page(media, title, lead, body):
    """Support, Privacy and the missing page: the horizon with the title over it, then the text on the page's own width."""
    body = re.sub(r"<p>(<code>(?:(?!</code>).)*</code>)</p>", r'<p class="command">\1</p>', curly(body))
    return f"""<section class="horizon sky">{media.layer("dusk", 2400, first=True)}{media.layer("flash0", 1200, "flash still", None)}{media.layer("dusk-front1", 2000, "front", None)}
  <div class="wrap"><h1>{title}</h1></div></section>
<section class="mist text"><div class="wrap prose"><p class="lead">{curly(lead)}</p>{body}</div></section>"""


CSS = r"""
/* Kornmod: a barley field at dusk with silent lightning.
   One type family, set light and large; mono only where a terminal would. Colour comes from the painting. */
@font-face { font-family: Ysabeau; font-weight: 400 700; font-display: swap; src: url(/fonts/ysabeau-latin-ext.woff2) format("woff2");
  unicode-range: U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+0304, U+0308, U+0329, U+1D00-1DBF, U+1E00-1E9F, U+1EF2-1EFF, U+2020, U+20A0-20AB, U+20AD-20C4, U+2113, U+2C60-2C7F, U+A720-A7FF; }
@font-face { font-family: Ysabeau; font-weight: 400 700; font-display: swap; src: url(/fonts/ysabeau-latin.woff2) format("woff2");
  unicode-range: U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+0304, U+0308, U+0329, U+2000-206F, U+20AC, U+2122, U+2191, U+2193, U+2212, U+2215, U+FEFF, U+FFFD; }
:root { color-scheme: light;
  --soil: #07080d; --night: #0d1a2b; --day: #bfd9e6; --mist: #edf2f4; --straw: #e9c08c; --ink: #14202e; --pane: #171e2a;
  --sans: Ysabeau, "Gill Sans", "Trebuchet MS", sans-serif;
  --ui: -apple-system, BlinkMacSystemFont, "Helvetica Neue", "Segoe UI", Arial, sans-serif;
  --mono: ui-monospace, "SF Mono", SFMono-Regular, Menlo, Consolas, monospace; }
* { box-sizing: border-box; }
[hidden] { display: none !important; }
html { -webkit-text-size-adjust: 100%; scroll-behavior: smooth; }
body { margin: 0; background: var(--soil); color: var(--ink); font: 500 20px/1.5 var(--sans); font-variant-numeric: lining-nums; -webkit-font-smoothing: antialiased; }
main { display: block; overflow-x: clip; background: var(--mist); }
p, h1, h2, h3, ul, ol, dl, dd, pre { margin: 0; padding: 0; }
ul, ol { list-style: none; }
a { color: inherit; text-underline-offset: 4px; text-decoration-thickness: 1px; }
a:hover { text-decoration-thickness: 2px; }
i, em { font-style: normal; }
button, input { font: inherit; color: inherit; }
:is(a, button, summary, input):focus-visible { outline: 3px solid var(--straw); outline-offset: 3px; border-radius: 6px; }
:is(.mist, .day, .straw) :is(a, button, summary, input):focus-visible { outline-color: var(--ink); }
.wrap { width: min(1272px, 100% - 2 * clamp(18px, 3.4vw, 44px)); margin: 0 auto; }
h1, h2 { font-weight: 400; letter-spacing: -.025em; line-height: .98; text-wrap: balance; }
.big { font-size: clamp(44px, 5.6vw, 84px); }
.mid { font-size: clamp(38px, 4.2vw, 62px); margin-bottom: 30px; }
.cols { display: flex; flex-wrap: wrap; gap: 48px clamp(40px, 8vw, 130px); }
.cols > * { flex: 1 1 340px; min-width: 0; }
.cols.end { align-items: flex-end; gap: 20px clamp(40px, 6vw, 96px); }
.cols.two, .cols.three { gap: 32px clamp(40px, 6vw, 96px); }
.cols.three > * { flex-basis: 280px; }
.mist, .day, .night-band { padding: clamp(80px, 10vw, 150px) 0; }
.mist { background: var(--mist); }

.pill { display: inline-flex; align-items: center; min-height: 54px; padding: 0 26px; border: 0; border-radius: 27px; background: var(--straw); color: var(--night);
  font-size: 21px; font-weight: 700; text-decoration: none; cursor: pointer; }
.pill:hover { background: #fff; }
.pill:focus-visible { border-radius: 27px; outline-color: #fff; }
.pill.ghost { padding: 0 22px; border: 1px solid rgba(255, 255, 255, .55); background: rgba(13, 26, 43, .5); color: #fff; font-size: 20px; font-weight: 600; }
.pill.ghost:hover { background: rgba(13, 26, 43, .8); }
.pill.small { flex: none; white-space: nowrap; min-height: 44px; margin-left: auto; padding: 0 20px; font: 700 18px/1 var(--sans); }

/* The header lies on the sky */
.site-header { position: absolute; z-index: 10; top: 0; left: 0; right: 0; color: #fff; }
.site-header .wrap { display: flex; align-items: center; gap: 30px; padding: 18px 0; }
.logo { display: inline-flex; align-items: center; gap: 11px; margin-right: auto; font-size: 27px; font-weight: 600; text-decoration: none; }
.logo img { width: 38px; height: 38px; }
.site-header nav { display: flex; gap: 30px; }
.site-header nav a { padding: 10px 0; font-size: 19px; text-decoration: none; }
.site-header nav a:hover { text-decoration: underline; }
.site-header nav .gh { display: inline-flex; gap: 7px; align-items: center; text-decoration: underline; }
.site-header .gh .ico { display: none; }

/* The painting: layers of one size, stacked in register */
.sky { position: relative; overflow: hidden; isolation: isolate; background: var(--night); color: #fff; }
.layer { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; object-position: 66% 100%; pointer-events: none; }
.flash { z-index: 1; mix-blend-mode: screen; opacity: .1; }
.f0 { opacity: .8; animation: strike 13s linear infinite; } .f1 { animation: strike 17s 4s linear infinite; } .f2 { animation: strike 23s 9s linear infinite; }
.still { opacity: .5; }
/* Two soft pulses, then dark: well under three flashes a second. */
@keyframes strike { 0%, 100% { opacity: .1; } 2% { opacity: .62; } 4% { opacity: .26; } 6.5% { opacity: 1; } 9% { opacity: .62; } 17% { opacity: .1; } }
.front { z-index: 3; }
.sway0, .sway1 { transform-origin: 50% 100%; }
.sway0 { animation: sway 11s ease-in-out infinite alternate; } .sway1 { animation: sway 8s ease-in-out infinite alternate-reverse; }
@keyframes sway { from { transform: scale(1.03) skewX(-.7deg); } to { transform: scale(1.03) skewX(.9deg); } }
.calm .layer { animation-play-state: paused; }

.hero { height: clamp(940px, 70vw, 1480px); }
.hero-text { display: flex; flex-wrap: wrap; align-content: flex-start; gap: 0 clamp(24px, 4vw, 64px); padding-top: clamp(104px, 11vw, 176px); }
.hero h1, .closing h2 { font-size: clamp(46px, 7.5vw, 114px); line-height: .96; letter-spacing: -.028em; text-shadow: 0 2px 40px rgba(13, 26, 43, .55); }
.hero h1 { position: relative; z-index: 5; flex: 1 0 100%; pointer-events: none; }
.intro { position: relative; z-index: 5; flex: 1 1 330px; max-width: 540px; padding-top: clamp(20px, 2.2vw, 34px); }
.intro p { margin-bottom: 26px; font-size: clamp(20px, 1.65vw, 25px); line-height: 1.38; text-shadow: 0 1px 18px rgba(13, 26, 43, .8); }
.actions { display: flex; flex-wrap: wrap; gap: 12px; }

/* The window in the barley: z-index 2, between the sky and the nearest stalks */
.stand { position: relative; flex: 1 1 500px; min-width: 0; max-width: 680px; margin: clamp(-90px, -3.6vw, -30px) 0 0 auto; }
.win { position: relative; z-index: 2; overflow: hidden; border: 1px solid rgba(190, 215, 245, .28); border-radius: 16px; background: #232c3b; color: #c3cddb;
  box-shadow: 0 30px 80px rgba(3, 8, 16, .6); font: 13px/1.62 var(--mono); transition: transform 1.1s cubic-bezier(.6, 0, .2, 1), visibility 0s;
  -webkit-mask-image: linear-gradient(#000 72%, transparent); mask-image: linear-gradient(#000 72%, transparent); }
.win.down { transform: translateY(150%); visibility: hidden; transition: transform 1.1s cubic-bezier(.6, 0, .2, 1), visibility 0s 1.1s; }
.bar { display: flex; align-items: center; gap: 8px; height: 58px; padding: 0 7px 0 16px; }
.lights { display: flex; gap: 8px; margin-right: 12px; } .lights i { width: 13px; height: 13px; border-radius: 50%; background: #ee6a5f; }
.lights i:nth-child(2) { background: #f5bd4f; } .lights i:nth-child(3) { background: #61c454; }
.tab { display: flex; align-items: center; gap: 9px; height: 38px; padding: 0 14px; border-radius: 19px; color: #a3b0c2; font: 500 14px var(--ui); }
.tab.on { padding: 0 18px 0 10px; background: #323d50; color: #fff; }
.dot { width: 9px; height: 9px; border-radius: 50%; } .rose { background: #e0a3a8; } .sage { background: #9ccaa5; }
.tile-svg { display: block; flex: none; width: 27px; height: auto; }
.panes { display: grid; grid-template-columns: repeat(auto-fit, minmax(270px, 1fr)); gap: 7px; padding: 0 7px 7px; }
.pane { min-width: 0; padding: 12px 16px; border: 1px solid #2b3649; border-radius: 11px; background: var(--pane); color: #a9b5c6; }
.pane.on { min-height: clamp(470px, 34vw, 720px); border-color: #35425a; color: #c3cddb; }
.stack { display: grid; grid-template-rows: 1fr 1.2fr; gap: 7px; min-width: 0; }
.who { display: flex; align-items: center; gap: 9px; margin-bottom: 12px; font: 500 13.5px var(--ui); }
.pane.on .who { color: #fff; } .who > span { color: #93a0b4; }
.pane p + p { margin-top: 8px; } .pane .who + p { margin-top: 0; }
.win pre { font: inherit; overflow: hidden; } .win pre b { font-weight: 400; color: #8fb7ee; } .win pre i, .win li i { color: #8cc79a; }
.win ol { margin-top: 6px; } .win li { white-space: pre; overflow: hidden; } .win time { color: #93a0b4; }
.gone { position: absolute; z-index: 5; inset: 8px 0 auto; }
.gone p { width: fit-content; max-width: 19em; margin-bottom: 16px; padding: 18px 24px; border-radius: 16px; background: rgba(13, 26, 43, .82); font-size: clamp(22px, 2vw, 30px); line-height: 1.25; }

.soil { background: var(--soil); color: #e6ddcc; padding: clamp(56px, 7vw, 110px) 0 clamp(80px, 10vw, 160px); }
.word { flex: 1.35 1 420px; color: #f4e3c8; font-size: clamp(30px, 3.9vw, 58px); font-weight: 400; line-height: 1.14; letter-spacing: -.015em; text-wrap: pretty; }
.soil h2 { margin-bottom: 14px; color: #fff; font-size: 30px; font-weight: 600; line-height: 1.15; letter-spacing: 0; }
.soil div > p + p { margin-top: 18px; }

.icons { gap: 56px clamp(40px, 6vw, 96px); }
.icons > div { flex-basis: 380px; }
.icons h2 { margin-bottom: 20px; } .icons h2 + p { max-width: 31em; margin-bottom: 34px; }
.icons label { display: block; margin-bottom: 8px; font-weight: 600; }
.cmd { display: flex; align-items: center; gap: 12px; max-width: 440px; height: 58px; margin-bottom: 34px; padding: 0 20px; border-radius: 14px; background: var(--pane); color: #fff; font: 18px var(--mono); }
.cmd i { color: #8cc79a; }
.cmd input { flex: 1; min-width: 0; height: 44px; border: 0; background: transparent; }
.cmd input:focus-visible { outline: 0; } .cmd:focus-within { outline: 3px solid #46718c; outline-offset: 3px; }
.big-tab { display: flex; align-items: center; gap: 22px; width: fit-content; max-width: 100%; padding: 16px 38px 16px 20px; border-radius: 52px; background: #fff; box-shadow: 0 18px 50px -18px rgba(20, 32, 46, .4); font: 500 27px var(--ui); }
#stack { position: relative; flex: none; width: 122px; height: 64px; }
#tab-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.card { position: absolute; top: 0; left: 0; width: 74px; height: 64px; border-radius: 18px; box-shadow: 0 0 0 2px #fff, 0 6px 14px rgba(20, 32, 46, .35); }
.card0 { z-index: 3; } .card1 { z-index: 2; left: 24px; transform: rotate(5deg) scale(.95); } .card2 { z-index: 1; left: 46px; transform: rotate(10deg) scale(.9); }
.tiles { flex: 1.25 1 440px; display: grid; grid-template-columns: repeat(auto-fill, minmax(58px, 1fr)); gap: 12px; align-content: start; }
.tiles button { display: block; width: 100%; padding: 0; border: 0; border-radius: 14px; background: none; cursor: pointer; transition: transform .18s; }
.tiles button:hover { transform: translateY(-4px) rotate(-4deg); }
.tiles button:focus-visible { border-radius: 14px; }
.tiles .tile-svg { width: 100%; }

.day { background: var(--day); }
.day h2 { max-width: 13em; margin-bottom: 22px; font-size: clamp(44px, 6.4vw, 98px); }
.narrow { max-width: 36em; }
.bars { display: grid; gap: 26px; margin: clamp(44px, 5vw, 76px) 0; }
.bars p { display: flex; justify-content: space-between; margin-bottom: 8px; }
.bars li::after { content: ""; display: block; height: 10px; border-radius: 0 5px 5px 0; background: #46718c; }
.bars .b0 { width: 57.4%; min-width: 220px; font-size: 24px; font-weight: 700; } .bars .b0::after { height: 26px; border-radius: 0 13px 13px 0; background: var(--ink); }
.bars .b1 { width: 93.6%; }

.compare { --split: 50%; height: clamp(720px, 68vw, 1400px); background: #83b4d2; }
.compare .flash { z-index: auto; }
.night { position: absolute; inset: 0; clip-path: inset(0 calc(100% - var(--split)) 0 0); }
.scene-window { position: absolute; left: 50%; top: max(31%, 350px); width: min(62%, 900px); min-width: min(340px, 92vw); transform: translateX(-50%);
  -webkit-mask-image: linear-gradient(#000 72%, transparent); mask-image: linear-gradient(#000 72%, transparent); }
.capture { display: block; width: 100%; height: auto; }
.compare-text { position: relative; z-index: 2; display: flex; flex-wrap: wrap; justify-content: space-between; align-items: flex-start; gap: 20px 40px; padding-top: clamp(48px, 6vw, 92px); pointer-events: none; }
.compare h2 { text-shadow: 0 2px 30px rgba(13, 26, 43, .45); }
.compare-text p { max-width: 20em; padding: 14px 20px; border-radius: 14px; background: var(--night); }
.compare input { position: absolute; z-index: 4; inset: 0; width: 100%; height: 100%; margin: 0; opacity: 0; cursor: ew-resize; touch-action: pan-y; }
.edge { position: absolute; z-index: 2; top: 0; bottom: 0; left: var(--split); width: 2px; margin-left: -1px; background: var(--straw); }
.knob { position: absolute; z-index: 3; top: 66%; left: var(--split); display: grid; place-items: center; width: 60px; height: 60px; margin-left: -30px; border-radius: 50%; background: var(--straw); box-shadow: 0 8px 26px rgba(7, 8, 13, .5); }
.knob svg { width: 30px; height: 30px; fill: none; stroke: var(--night); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
.compare input:focus-visible ~ .knob { outline: 3px solid #fff; outline-offset: 3px; }
.compare input[hidden] ~ .knob { display: none; }

.night-band { background: var(--night); color: #d5e0ec; }
.night-band :is(h2, h3) { color: #fff; }
.night-band .end h2 { flex: 1.3 1 420px; }
.sync-panes { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 10px; margin: 36px 0 clamp(48px, 5vw, 76px); }
.sync { display: block; height: 176px; overflow: hidden; padding: 16px 20px; border-color: #4b6488; border-radius: 14px; font: 15px/1.7 var(--mono); cursor: text; }
.sync:focus-within { border-color: #a9cdfb; }
.sync .who { font-size: 15px; color: #fff; } .sync em { margin-left: auto; color: #a9cdfb; }
.past { display: block; overflow: hidden; color: #93a0b4; white-space: pre; }
.line { display: flex; gap: 9px; } .line i { color: #8cc79a; }
.line input { flex: 1; min-width: 0; padding: 0; border: 0; background: transparent; color: #fff; } .line input:focus-visible { outline: 0; }
h3 { margin-bottom: 8px; font-size: 28px; font-weight: 600; line-height: 1.2; }
.night-band .two p { max-width: 30em; }

.just { display: grid; gap: 15px; font-size: 21px; line-height: 1.4; }
.keys { display: grid; grid-template-columns: auto 1fr; gap: 13px 24px; align-items: center; font-size: 21px; }
.keys dt { display: flex; gap: 6px; }
.combo { font-family: var(--ui); font-size: .92em; white-space: nowrap; }
kbd { display: grid; place-items: center; min-width: 38px; height: 38px; border-radius: 9px; background: #fff; box-shadow: 0 0 0 1px #c5d2da, 0 3px 0 #b3c3cd; font: 500 17px var(--ui); }

.straw { background: var(--straw); padding: clamp(80px, 11vw, 170px) 0; }
.straw h2 { margin-bottom: clamp(32px, 4vw, 60px); font-size: clamp(54px, 10.4vw, 160px); line-height: .9; letter-spacing: -.035em; }
.straw p { font-size: 22px; line-height: 1.42; }

.questions > h2 { flex: 1 1 300px; } .questions > div { flex: 2 1 480px; }
.questions details { border-bottom: 1px solid #b9c8d1; }
.questions summary { display: flex; justify-content: space-between; align-items: center; gap: 20px; min-height: 68px; font-size: 25px; font-weight: 600; line-height: 1.25; list-style: none; cursor: pointer; }
summary::-webkit-details-marker { display: none; }
.questions summary::after { content: "+"; font-size: 34px; font-weight: 400; } .questions [open] summary::after { transform: rotate(45deg); }
.questions details p { max-width: 34em; padding-bottom: 24px; }
.faq-more { margin-top: 28px; }

.closing { height: clamp(620px, 60vw, 1240px); }
.closing .wrap { position: relative; z-index: 4; padding-top: clamp(60px, 6vw, 110px); }
.closing h2 { margin-bottom: 28px; }
.last { display: flex; flex-wrap: wrap; align-items: center; gap: 14px 22px; } .last span { text-shadow: 0 1px 14px rgba(13, 26, 43, .95), 0 0 4px rgba(13, 26, 43, .6); }

/* Support, Privacy and the missing page */
.horizon { height: clamp(320px, 32vw, 500px); }
.horizon .layer { object-position: 66% 76%; }
.horizon .wrap { position: relative; z-index: 4; display: flex; align-items: center; height: 72%; padding-top: 80px; }
.horizon h1 { font-size: clamp(46px, 7.5vw, 110px); text-shadow: 0 2px 40px rgba(13, 26, 43, .6); }
.text { padding: clamp(48px, 6vw, 90px) 0 clamp(80px, 10vw, 150px); }
.prose > * { max-width: 40em; }
.prose .lead { max-width: 30em; margin-bottom: 40px; font-size: clamp(23px, 2.2vw, 32px); line-height: 1.32; }
.prose h2 { margin: 52px 0 12px; font-size: 30px; font-weight: 600; line-height: 1.2; letter-spacing: 0; }
.prose p { margin-bottom: 16px; overflow-wrap: break-word; }
.prose code { font: .84em/1.5 var(--mono); }
.prose .command { max-width: none; } .command code { display: block; width: fit-content; max-width: 100%; padding: 16px 20px; overflow-x: auto; border-radius: 14px; background: var(--pane); color: #fff; white-space: pre; }
.prose .contacts { display: flex; flex-wrap: wrap; gap: 24px clamp(40px, 6vw, 96px); max-width: none; }
.contact { font-size: 24px; font-weight: 600; overflow-wrap: anywhere; } .contact .ico { display: none; } .contact small { display: block; font-size: 19px; font-weight: 500; }

/* The shared Lokal footer, on the soil under the field */
.site-footer { --ink: #f2ebdf; --ink-2: #cfc6b5; --ink-3: #a79f90; --line: #2b2c33; --card: #15161d; --bg-soft: var(--soil); --accent-soft: #23252e; --shadow: 0 20px 50px rgba(0, 0, 0, .6); color-scheme: dark; }

/* Long words may break in the languages that have them */
:is(h1, h2, h3) { hyphens: auto; hyphenate-limit-chars: 12 5 5; overflow-wrap: break-word; }

/* Japanese and Korean: the Mac's own fonts, light and large, with room between the lines and breaks between phrases */
:lang(ja) { --sans: "Hiragino Sans", "Hiragino Kaku Gothic ProN", "Yu Gothic", "Noto Sans JP", sans-serif; word-break: auto-phrase; line-break: strict; }
:lang(ko) { --sans: "Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans KR", sans-serif; word-break: keep-all; }
html:is(:lang(ja), :lang(ko)) {
  body { font-size: 17px; line-height: 1.75; font-weight: 400; }
  :is(h1, h2, .word) { font-weight: 300; letter-spacing: 0; line-height: 1.25; }
  :is(.hero h1, .closing h2) { font-size: clamp(40px, 6.2vw, 94px); line-height: 1.16; }
  .horizon h1 { font-size: clamp(30px, 6vw, 84px); }
  :is(.big, .day h2) { font-size: clamp(34px, 4.3vw, 64px); }
  .mid { font-size: clamp(30px, 3vw, 44px); }
  .word { font-size: clamp(24px, 2.7vw, 40px); line-height: 1.6; }
  .straw h2 { font-size: clamp(42px, 7.6vw, 116px); line-height: 1.12; }
  :is(.soil h2, h3, .prose h2) { font-size: 24px; font-weight: 600; line-height: 1.4; }
  .intro p { font-size: clamp(17px, 1.35vw, 20px); line-height: 1.75; }
  :is(.just, .keys, .straw p) { font-size: 18px; line-height: 1.7; }
  .questions summary { font-size: 20px; }
  .prose .lead { font-size: clamp(19px, 1.7vw, 24px); line-height: 1.7; }
  .pill { font-size: 17px; }
  .gone p { font-size: clamp(18px, 1.6vw, 23px); line-height: 1.6; }
}

@media (max-width: 960px) {
  .hero { height: 1120px; }
  .stand { flex-basis: 100%; max-width: none; margin-top: 30px; }
}
@media (max-width: 760px) {
  .site-header nav a:not(.gh), .tab:not(.on) { display: none; }
  .compare { height: 780px; }
  .scene-window { top: 410px; }
}
@media (max-width: 420px) {
  .lights { margin-right: 2px; } .tab.on { padding-right: 12px; } .tab .dot { display: none; } .pill.small { padding: 0 15px; font-size: 17px; }
}
@media (prefers-reduced-motion: reduce) {
  html { scroll-behavior: auto; }
  .layer { animation: none !important; } .win, .win.down, .tiles button { transition: none; }
}
"""

JS = r"""
// Everything the page needs to read is in the HTML; this adds the parts that answer a click or a key.
const $ = (id) => document.getElementById(id);
const still = matchMedia("(prefers-reduced-motion: reduce)");
document.querySelectorAll("[data-js]").forEach((e) => { e.hidden = false; });

// The weather rests while it is off screen.
if ("IntersectionObserver" in window) {
  const watch = new IntersectionObserver((all) => all.forEach((e) => e.target.classList.toggle("calm", !e.isIntersecting)));
  document.querySelectorAll("[data-weather]").forEach((e) => watch.observe(e));
}

document.querySelectorAll("[data-copy]").forEach((button) => {
  if (!navigator.clipboard) return;
  button.hidden = false;
  const label = button.textContent;
  let timer;
  button.addEventListener("click", () => navigator.clipboard.writeText(button.dataset.copy).then(() => {
    button.textContent = button.dataset.done;
    clearTimeout(timer);
    timer = setTimeout(() => { button.textContent = label; }, 2200);
  }, () => {}));
});

// Quit Lyn: the window sinks into the barley and the dev server carries on.
if ($("win")) {
  const paths = ["/", "/field", "/api/rain", "/barley.css", "/api/wind", "/field/3", "/main.ts"];
  const start = Date.now() - 9 * 1300;
  let count = 9, closedAt = null, timer;
  const draw = () => {
    [...$("log").children].forEach((row, i) => {
      const n = count - 8 + i;
      row.firstChild.textContent = new Date(start + n * 1300).toTimeString().slice(0, 8);
      row.childNodes[1].textContent = "  GET " + paths[(n * 5) % 7].padEnd(11) + "  ";
      row.lastChild.textContent = "  " + (2 + (n * 7) % 6) + " ms";
    });
    if (closedAt === null) return;
    const more = count - closedAt, say = $("gone-text").dataset;
    $("gone-text").textContent = more === 0 ? say.none : more === 1 ? say.one : say.many.replace("{n}", more);
  };
  const run = () => {
    clearInterval(timer);
    if (!still.matches) timer = setInterval(() => { if (!document.hidden) { count += 1; draw(); } }, 1300);
  };
  const toggle = () => {
    const quitting = closedAt === null;
    if (!quitting && still.matches) count += 5;
    closedAt = quitting ? count : null;
    $("win").classList.toggle("down", quitting);
    $("gone").hidden = !quitting;
    draw();
    if (quitting) $("open").focus({ preventScroll: true });
    else $("quit").focus({ preventScroll: true });
  };
  $("quit").hidden = false;
  $("quit").addEventListener("click", toggle);
  $("open").addEventListener("click", toggle);
  still.addEventListener("change", run);
  draw();
  run();
}

// A command, or an icon, goes to the front of the tab's stack of cards.
if ($("try")) {
  const tiles = document.querySelector(".tiles"), aliases = JSON.parse(tiles.dataset.aliases);
  const find = (name) => tiles.querySelector(`[data-icon="${CSS.escape(name)}"]`);
  let recent = ["claude", "vite", "git"];
  const show = (name) => {
    recent = [name, ...recent.filter((n) => n !== name)].slice(0, 3);
    $("stack").replaceChildren(...recent.map((n, i) => {
      const card = find(n).firstElementChild.cloneNode(true);
      card.setAttribute("class", "card card" + i);
      return card;
    }));
    $("tab-name").textContent = name;
  };
  $("try").hidden = false;
  $("cmd").addEventListener("input", (e) => {
    const word = e.target.value.trim().split(/\s+/)[0].split("/").pop().toLowerCase();
    const name = word && find(word) ? word : Object.hasOwn(aliases, word) ? aliases[word] : null;
    if (name && name !== recent[0]) show(name);
  });
  tiles.addEventListener("click", (e) => {
    const button = e.target.closest("[data-icon]");
    if (button) { $("cmd").value = button.dataset.icon; show(button.dataset.icon); }
  });
}

// Drag from dusk to morning.
if ($("compare")) {
  const range = $("compare").querySelector("input");
  const move = () => $("compare").style.setProperty("--split", range.value + "%");
  range.hidden = false;
  range.addEventListener("input", move);
  move();
}

// Synced panes: what one input gets, they all get.
if ($("sync")) {
  const inputs = [...$("sync").querySelectorAll("input")];
  const past = ["git status"];
  $("sync").addEventListener("input", (e) => inputs.forEach((i) => { if (i !== e.target) i.value = e.target.value; }));
  $("sync").addEventListener("keydown", (e) => {
    if (e.key !== "Enter" || e.isComposing || !e.target.value.trim()) return;
    past.push(e.target.value);
    inputs.forEach((i) => { i.value = ""; });
    $("sync").querySelectorAll(".past").forEach((p) => { p.textContent = past.slice(-3).map((c) => "❯ " + c).join("\n"); });
  });
}
"""
