"""Lokal footer: the shared footer for every Lokal app site (newsletter sign-up and a hand of Lokal app icons).

Master copy: ~/code/workbench/lokal-footer/lokal_footer.py. install.py copies it into each site as tools/lokal_footer.py
(with the assets in tools/lokal-footer/) and calls apply() at the end of the site's build. Change the master and
re-run install.py; don't edit a site's copy.

apply() rewrites the site's built pages in place:
- The footer's grid (brand, tagline, "Made by ... Lokal", links, language menu) becomes two rows: the product (icon,
  name, description) with the language menu on the right, then the Lokal line: a hand of six Lokal app icons with an
  empty slot for the next app, the site's own translated "Made by ... Lokal" sentence plus "Hear when the next one is
  out.", and an email field that signs up for the Lokal newsletter (lokal.theill.com/api/newsletter/subscribe, double
  opt-in). The footer links (Support, Privacy, Guides) are dropped (Peter, 2026-11-16). Anything after the grid (a
  trademark note, a licence line) stays where it is.
- Links lokal-footer.css (Schibsted Grotesk, self-hosted) and lokal-footer.js, copied into <site>/lokal-footer/.
- Opens the site's Content-Security-Policy (_headers or a <meta> tag) for exactly what the footer needs.
Running it twice is harmless: pages that already have the new footer are left alone.
"""
import hashlib
import os
import random
import re
import shutil

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.join(HERE, "lokal-footer")  # in a site: tools/lokal-footer/; in the workbench: assets/
if not os.path.isdir(ASSETS):
    ASSETS = os.path.join(HERE, "assets")
LOKAL = "https://lokal.theill.com"
HAND = 6

# Apps on the App Store in every language, from lokal.theill.com/apps.json (install.py refreshes this list). The build
# writes a hand from it into every page; the script deals a fresh one from the live list on every page load.
APPS = [
    # APPS:BEGIN
    ("referat", "Referat"), ("skan", "Skan"), ("oplaes", "Oplæs"), ("udfyld", "Udfyld"),
    ("undertekst", "Undertekst"), ("arv", "Arv"), ("levende", "Levende"), ("babyart", "Baby Art"),
    ("sporloes", "Sporløs"), ("rydop", "Rydop"), ("kode", "Kode"), ("fjernbetjening", "Fjernbetjening"),
    ("stille", "Stille"), ("terpe", "Terpe"), ("glimt", "Glimt"), ("heltebog", "Heltebog"),
    ("loebeplan", "Løbeplan"), ("tabel", "Tabel"), ("snup", "Snup"), ("anoto", "Anoto"),
    ("donttouch", "Don't Touch"), ("dobbeltop", "Dobbelt Op"), ("molly", "Molly"),
    ("klodser", "Klodser"), ("pandeleg", "Pandeleg"),
    # APPS:END
]

# Per Lokal language. button, placeholder, label, invalid and error are Lokal's own newsletter texts (tools/text.py);
# next, sent, all_apps and next_one are new for the footer.
TEXT = {
    "en": dict(next="Hear when the next one is out.", sent="Almost there. Check your inbox to confirm.",
               all_apps="All Lokal apps", next_one="The next one", button="Subscribe", placeholder="you@example.com",
               label="Your email", invalid="That email doesn't look right", error="That didn't work"),
    "da": dict(next="Hør, når den næste kommer.", sent="Næsten færdig. Tjek din indbakke for at bekræfte.",
               all_apps="Alle Lokal-apps", next_one="Den næste", button="Tilmeld", placeholder="dig@eksempel.dk",
               label="Din e-mail", invalid="Den e-mail ser ikke rigtig ud", error="Det gik ikke"),
    "de": dict(next="Erfahre, wann die nächste erscheint.", sent="Fast geschafft. Bestätige in deinem Posteingang.",
               all_apps="Alle Lokal-Apps", next_one="Die nächste", button="Anmelden", placeholder="du@beispiel.de",
               label="Deine E-Mail", invalid="Diese E-Mail-Adresse sieht nicht richtig aus", error="Das hat nicht geklappt"),
    "fr": dict(next="Soyez prévenu quand la prochaine sort.", sent="Presque fini. Vérifiez votre boîte de réception pour confirmer.",
               all_apps="Toutes les apps Lokal", next_one="La prochaine", button="S'inscrire", placeholder="vous@exemple.fr",
               label="Votre e-mail", invalid="Cette adresse e-mail semble incorrecte", error="Ça n'a pas marché"),
    "es": dict(next="Entérate cuando salga la próxima.", sent="Casi listo. Revisa tu bandeja de entrada para confirmar.",
               all_apps="Todas las apps de Lokal", next_one="La próxima", button="Suscribirme", placeholder="tu@ejemplo.es",
               label="Tu correo", invalid="Ese correo no parece correcto", error="No ha funcionado"),
    "ja": dict(next="次のアプリが出たらお知らせします。", sent="あと少しです。受信トレイのメールで登録を確認してください。",
               all_apps="Lokalのアプリ一覧", next_one="次のアプリ", button="登録する", placeholder="you@example.com",
               label="メールアドレス", invalid="メールアドレスが正しくないようです", error="うまくいきませんでした"),
    "ko": dict(next="다음 앱이 나오면 알려 드려요.", sent="거의 다 됐어요. 받은편지함에서 확인해 주세요.",
               all_apps="Lokal 앱 전체 보기", next_one="다음 앱", button="구독하기", placeholder="you@example.com",
               label="이메일 주소", invalid="이메일 주소가 올바르지 않습니다", error="처리하지 못했습니다"),
    "it": dict(next="Scopri quando esce la prossima.", sent="Ci siamo quasi. Controlla la posta per confermare.",
               all_apps="Tutte le app Lokal", next_one="La prossima", button="Iscriviti", placeholder="tu@esempio.it",
               label="La tua email", invalid="Questo indirizzo non sembra valido", error="Qualcosa non ha funzionato"),
    "nl": dict(next="Hoor het als de volgende uitkomt.", sent="Bijna klaar. Bevestig via de mail in je inbox.",
               all_apps="Alle Lokal-apps", next_one="De volgende", button="Aanmelden", placeholder="jij@voorbeeld.nl",
               label="Je e-mailadres", invalid="Dat e-mailadres klopt niet helemaal", error="Dat is niet gelukt"),
    "sv": dict(next="Få veta när nästa kommer.", sent="Nästan klart. Bekräfta via mejlet i din inkorg.",
               all_apps="Alla Lokal-appar", next_one="Nästa", button="Anmäl mig", placeholder="du@exempel.se",
               label="Din e-postadress", invalid="Den e-postadressen ser inte rätt ut", error="Det gick inte"),
    "nb": dict(next="Få beskjed når den neste kommer.", sent="Nesten ferdig. Bekreft via e-posten i innboksen din.",
               all_apps="Alle Lokal-apper", next_one="Den neste", button="Meld meg på", placeholder="du@eksempel.no",
               label="E-postadressen din", invalid="Den e-postadressen ser ikke riktig ut", error="Det gikk ikke"),
    "pt": dict(next="Saiba quando o próximo sair.", sent="Quase lá. Confira sua caixa de entrada para confirmar.",
               all_apps="Todos os apps da Lokal", next_one="O próximo", button="Inscrever-se", placeholder="voce@exemplo.com.br",
               label="Seu e-mail", invalid="Esse e-mail não parece certo", error="Não deu certo"),
}

PLUS = '<svg class="plus" viewBox="0 0 12 12" aria-hidden="true"><path d="M6 1.75v8.5M1.75 6h8.5"/></svg>'
TICK = '<svg class="done" viewBox="0 0 12 12" aria-hidden="true"><path d="M2.25 6.4l2.5 2.5 5-5.4"/></svg>'
# The paper plane in the Subscribe button (Peter, 2026-11-16): a folded plane pointing up-right, top wing, the far
# side of the body and the keel fold. While the sign-up travels the button folds into a circle around it; when it
# lands the plane flies out, turns back towards the icons and bursts into confetti (lokal-footer.js).
PLANE = ('<svg class="plane" viewBox="0 0 24 24" aria-hidden="true"><path d="M22 2 1.8 10.2l8 2.6z"/>'
         '<path d="M22 2 9.8 12.8l4.6 9z" opacity=".78"/><path d="m9.8 12.8.5 6.6 3-3.1z" opacity=".55"/></svg>')
ICON_SRC = re.compile(r'<img (?!crossorigin)(src="https://lokal\.theill\.com/img/apps/)')
OLD_BUTTON = re.compile(r'<button type="submit">([^<]*)</button>')

# The footer grid: from its opening div to the nav that closes it (language menu, or the links on sites without one).
GRID = re.compile(r'<div class="footer-top">(?P<body>.*?</nav>)\s*</div>', re.S)


def esc(text):
    return text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace('"', "&quot;")


def lokal_lang(page):
    """The page's <html lang>, as one of Lokal's language codes (pt-BR is pt; anything else is English)."""
    m = re.search(r'<html[^>]*\blang="([^"]+)"', page)
    code = (m.group(1) if m else "en").lower()
    code = {"no": "nb", "nn": "nb"}.get(code[:2], code[:2])
    return code if code in TEXT else "en"


def hand(slug, lang):
    """Six Lokal apps (never this site's own), the same for a page on every build so rebuilds don't churn the HTML."""
    rng = random.Random(f"{slug}/{lang}")
    picks = rng.sample([a for a in APPS if a[0] != slug], HAND)
    return "".join(f'<span class="footer-lokal-card"><img crossorigin="anonymous" src="{LOKAL}/img/apps/{s}.png" alt="" title="{esc(n)}" '
                   f'data-slug="{s}" width="26" height="26" loading="lazy"></span>' for s, n in picks)


def lokal_line(slug, lang, made):
    t = TEXT[lang]
    made_inner = re.sub(r'^<p class="footer-made">|</p>$', "", made.strip())
    return (f'<form class="footer-lokal" method="post" action="{LOKAL}/api/newsletter/subscribe" '
            f'data-invalid="{esc(t["invalid"])}" data-error="{esc(t["error"])}">'
            f'<input type="hidden" name="lang" value="{lang}"><input type="hidden" name="source" value="{slug}.theill.com">'
            f'<a class="footer-lokal-apps" href="{LOKAL}/" title="{esc(t["all_apps"])}" data-self="{slug}">{hand(slug, lang)}'
            f'<span class="footer-lokal-next" title="{esc(t["next_one"])}" aria-hidden="true">{PLUS}{TICK}</span></a>'
            f'<p class="footer-lokal-text footer-made">{made_inner} <b>{esc(t["next"])}</b></p>'
            f'<label class="footer-news-label" for="footer-news-email">{esc(t["label"])}</label>'
            f'<div class="footer-news-field"><input id="footer-news-email" type="email" name="email" required maxlength="254" '
            f'autocomplete="email" placeholder="{esc(t["placeholder"])}"><button type="submit"><span class="lbl">{esc(t["button"])}</span>{PLANE}</button></div>'
            f'<label class="hp" aria-hidden="true">Website <input name="website" tabindex="-1" autocomplete="off"></label>'
            f'<p class="footer-news-done" role="status">{esc(t["sent"])}</p>'
            f'<p class="footer-news-error" role="alert"></p></form>')


FOOTER_LINKS = re.compile(r'<nav class="footer-links".*?</nav>', re.S)


def rewrite_footer(page, slug):
    if "footer-lokal" in page:  # already the new footer: bring an older version up to date
        start = page.find('<div class="footer-side">')
        if start >= 0:  # drop the links an older version kept
            end = page.find('<form class="footer-lokal"', start)
            page = page[:start] + FOOTER_LINKS.sub("", page[start:end]) + page[end:]
        start = page.find('<form class="footer-lokal"')
        end = page.find("</form>", start)
        form = ICON_SRC.sub(r'<img crossorigin="anonymous" \1', page[start:end])
        form = OLD_BUTTON.sub(lambda m: f'<button type="submit"><span class="lbl">{m.group(1)}</span>{PLANE}</button>', form)
        return page[:start] + form + page[end:]
    start = page.find('<footer class="site-footer')
    if start < 0:
        return page
    end = page.find("</footer>", start)
    footer = page[start:end]
    grid = GRID.search(footer)
    if not grid:
        raise SystemExit(f"lokal_footer: can't find the footer grid in a {slug} page")
    body = grid.group("body")
    grab = lambda pattern: (re.search(pattern, body, re.S) or [""])[0]
    brand, tagline, made = grab(r'<a class="footer-brand".*?</a>'), grab(r'<p class="footer-tagline">.*?</p>'), grab(r'<p class="footer-made">.*?</p>')
    lang_menu = grab(r'<nav class="footer-lang".*?</nav>')
    if not (brand and made):
        raise SystemExit(f"lokal_footer: a {slug} footer has no brand or 'Made by' line")
    new = (f'<div class="footer-top"><div class="footer-main"><div class="footer-product">{brand}{tagline}</div>'
           f'<div class="footer-side">{lang_menu}</div></div>'
           f'{lokal_line(slug, lokal_lang(page), made)}</div>')
    footer = footer[:grid.start()] + new + footer[grid.end():]
    return page[:start] + footer + page[end:]


def site_colours(ink, bg):
    """The site's two colours, as a rule at the end of its copy of lokal-footer.css (not an inline style, which a strict
    Content-Security-Policy would block)."""
    return f"\n/* This site's colours (set by its build). */\n.footer-lokal {{ --news-ink: {ink}; --news-bg: {bg}; }}\n"


def version(extra=""):
    h = hashlib.sha256(extra.encode())
    for name in sorted(os.listdir(ASSETS)):
        with open(os.path.join(ASSETS, name), "rb") as f:
            h.update(f.read())
    return h.hexdigest()[:8]


def link_assets(page, v):
    if "footer-lokal" not in page:
        return page
    if "/lokal-footer/lokal-footer.css" in page:  # already linked: bring the version up to date
        return re.sub(r"(/lokal-footer/lokal-footer\.(?:css|js))\?v=\w+", lambda m: f"{m.group(1)}?v={v}", page)
    page = page.replace("</head>", f'<link rel="stylesheet" href="/lokal-footer/lokal-footer.css?v={v}">\n</head>', 1)
    return page.replace("</body>", f'<script src="/lokal-footer/lokal-footer.js?v={v}" defer></script>\n</body>', 1)


# What the footer needs from a Content-Security-Policy: its own files, Lokal's icons and app list, and the sign-up.
CSP_NEEDS = {"style-src": ["'self'"], "font-src": ["'self'"], "script-src": ["'self'"],
             "img-src": [LOKAL], "connect-src": [LOKAL], "form-action": [LOKAL]}


def open_csp(policy):
    parts = [p.strip() for p in policy.split(";") if p.strip()]
    names = [p.split()[0] for p in parts]
    for name, sources in CSP_NEEDS.items():
        if name in names:
            i = names.index(name)
            values = [v for v in parts[i].split()[1:] if v != "'none'"]
            parts[i] = " ".join([name] + values + [s for s in sources if s not in values])
        else:
            parts.append(" ".join([name] + sources))
            names.append(name)
    return "; ".join(parts)


def patch_meta_csp(page):
    """A page can carry its policy in a <meta http-equiv> tag instead of (or as well as) _headers."""
    if "footer-lokal" not in page:
        return page
    return re.sub(r'(<meta http-equiv="Content-Security-Policy" content=")([^"]+)(")',
                  lambda m: m.group(1) + open_csp(m.group(2)) + m.group(3), page)


def patch_headers(site_dir):
    path = os.path.join(site_dir, "_headers")
    if not os.path.exists(path):
        return
    with open(path, encoding="utf-8") as f:
        text = f.read()
    new = re.sub(r"(Content-Security-Policy:\s*)([^\n]+)", lambda m: m.group(1) + open_csp(m.group(2)), text)
    if new != text:
        with open(path, "w", encoding="utf-8") as f:
            f.write(new)


def apply(site_dir, slug, ink="currentColor", bg="Canvas"):
    """Rewrite the footer of every built page in site_dir. slug is the site's Lokal slug (its subdomain), ink and bg
    are CSS colours (usually the site's own custom properties) for the typed text and the button, and the background
    behind the icons."""
    site_dir = os.path.normpath(site_dir)
    v = version(site_colours(ink, bg))
    changed = 0
    for root, _, files in os.walk(site_dir):
        if os.path.relpath(root, site_dir).split(os.sep)[0] == "lokal-footer":
            continue
        for name in files:
            if not name.endswith(".html"):
                continue
            path = os.path.join(root, name)
            with open(path, encoding="utf-8") as f:
                page = f.read()
            new = patch_meta_csp(link_assets(rewrite_footer(page, slug), v))
            if new != page:
                with open(path, "w", encoding="utf-8") as f:
                    f.write(new)
                changed += 1
    shutil.copytree(ASSETS, os.path.join(site_dir, "lokal-footer"), dirs_exist_ok=True)
    with open(os.path.join(site_dir, "lokal-footer", "lokal-footer.css"), "a", encoding="utf-8") as f:
        f.write(site_colours(ink, bg))
    patch_headers(site_dir)
    print(f"lokal_footer: {changed} pages")
