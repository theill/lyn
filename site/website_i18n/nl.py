# Dutch website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come from build_website.
T = {
    "lang": "nl", "locale": "nl_NL", "prefix": "/nl/",
    "title": "Lyn – een rustige, snelle terminal voor de Mac, open source",
    "description": "Lyn is een gratis opensourceterminal voor macOS in Rust: echte programma-iconen in tabbladen en "
                   "panelen, shells die een herstart overleven, geen telemetrie.",
    "og_tagline": "Een rustige, snelle terminal voor de Mac.",
    "nav": [("#functies", "Functies"), ("#privacy", "Privacy"), ("#vragen", "Vragen")],
    "support": "Support", "privacy": "Privacy", "nav_label": "Hoofdmenu", "lang_label": "Taal",
    "github": "GitHub",
    "field": {
        "title_lines": ["Bliksem zonder", "donder."],
        "lead": "Lyn is een terminal voor de Mac. Hij antwoordt in 27 microseconden, houdt je shells "
                "draaiende als hij stopt, en maakt over geen van beide lawaai.",
        "download": "Download voor de Mac",
        "brew": "Kopieer Homebrew-opdracht",
        "brew_done": "Opdracht gekopieerd",
        "quit": "Stop Lyn",
        "open": "Open Lyn",
        "closed": "Lyn is gestopt. Alle drie de shells draaien nog, en de dev-server blijft antwoorden.",
        "closed_one": "Lyn is gestopt. Alle drie de shells draaien nog, en de dev-server heeft nog 1 verzoek "
                      "beantwoord.",
        "closed_many": "Lyn is gestopt. Alle drie de shells draaien nog, en de dev-server heeft nog {n} "
                       "verzoeken beantwoord.",
        "word": "Weerlicht heet het, als het eind augustus boven het graan bliksemt en de donder te ver weg "
                "is om te horen. De Denen noemen het kornmod. En lyn is hun woord voor de bliksem zelf.",
        "survive_title": "Afsluiten. Heropenen. Draait nog.",
        "survive": ["Een kleine helper houdt je shells in leven als Lyn stopt, crasht of wordt bijgewerkt. "
                    "Open Lyn binnen tien minuten opnieuw en elk paneel is terug met zijn uitvoer: vim, de "
                    "dev-server en de agent die je midden in een zin achterliet.",
                    "Tabbladen, namen, kleuren, splitsingen en mappen komen ook terug. Bewaar een venster als"
                    " werkruimtebestand en commit het bij je project."],
        "icons_title": "Zie wat waar draait",
        "icons_text": "Elk tabblad en elk paneel draagt het icoon van het programma dat erin draait. Splits "
                      "een tabblad en het waaiert uit in één kaartje per paneel. Dit zijn {shown} van de "
                      "{total} ingebouwde iconen. Bij de prompt gebruikt Lyn dat van je project.",
        "icons_label": "Typ een opdracht of kies een icoon",
        "fast_title": "Beantwoord voordat het geluid een centimeter ver is",
        "fast_text": "Programma’s stellen de terminal de hele dag vragen: waar staat de cursor, welke kleur "
                     "is dit. Lyn antwoordt in 27 microseconden. In die tijd komt de donder 9 millimeter ver."
                     " Zo ver komt hij terwijl elke terminal nadenkt.",
        "fast_chart": "Zo ver komt geluid voordat elke terminal antwoordt",
        "fast_bars": [("Lyn, 27 µs", "9 mm"), ("Ghostty, 44 µs", "15 mm"), ("Rex, 47 µs", "16 mm")],
        "fast_notes": ["Van starten tot een shell waarin je kunt typen duurt 141 milliseconden.",
                       "Bij het printen van 20.000 regels is het gelijkspel. Alle drie zijn binnen 3 "
                       "milliseconden van elkaar klaar.",
                       "Medianen, met de drie om beurten op dezelfde Mac."],
        "fast_link": "Hoe er gemeten is, met de ruwe cijfers",
        "look_title": ["Donker in de schemer,", "licht in de ochtend"],
        "look_text": "Lyn volgt je Mac tussen licht en donker, of blijft bij wat jij kiest.",
        "look_drag": "Sleep over het veld.",
        "look_label": "Vergelijk donkere en lichte weergave",
        "look_light": "Lyn met drie tabbladen in een afgeronde balk en drie panelen: een git log, vim met "
                      "zijn eigen donkere achtergrond, en een testrun",
        "look_dark": "Hetzelfde Lyn-venster in donkere weergave",
        "sync_title": "Eén keer typen, in elk paneel uitvoeren",
        "sync_text": "Druk op ⌘⇧I en wat je typt gaat naar elk paneel in het tabblad, tot je er nog eens op "
                     "drukt. Probeer het: klik op een paneel en typ.",
        "synced": "Sync",
        "sync_label": "Opdracht voor {folder}",
        "more": [("Vraag een tweede mening",
                  "⌘⇧E neemt het antwoord uit het ene paneel en legt het voor aan de agent in een ander, met "
                  "de vraag of het klopt."),
                 ("Pak een paneel op en verplaats het",
                  "Sleep een paneel aan zijn kop om het met een ander te wisselen, aan één kant vast te "
                  "zetten of een hele kolom te geven.")],
        "just_title": "Wat een terminal gewoon moet kunnen",
        "just": ["Afbeeldingen in de tekst en kleuremoji, vlaggen en 👩‍💻 inbegrepen",
                 "Het Kitty-toetsenbordprotocol, zodat Shift-Return bij Claude Code aankomt",
                 "Een opdrachtjournaal met het resultaat van elke opdracht en hoe lang die duurde",
                 "Een melding als een lange opdracht klaar is in een paneel dat je niet ziet",
                 "Zoeken dat treffers vindt over afgebroken regels heen en in de hele scrollback",
                 "Opdrachten worden groen terwijl je typt, zodra zsh ze kan uitvoeren",
                 "Bracketed paste, met een voorbeeld voordat je meerdere regels plakt",
                 "Twaalf talen, waaronder Nederlands"],
        "keys_title": "Alles vanaf het toetsenbord",
        "keys": [("⌘ T", "Nieuw tabblad"),
                 ("⌘ D", "Rechts splitsen"),
                 ("⌘ ⇧ D", "Onder splitsen"),
                 ("⌘ ⇧ ↩", "Paneel inzoomen"),
                 ("⌘ P", "Opdrachtpalet"),
                 ("⌘ F", "Scrollback doorzoeken"),
                 ("⌘ G", "Git-paneel"),
                 ("⌘ ⇧ H", "Opdrachtjournaal")],
        "private_title": ["Niets verlaat", "je Mac"],
        "private": ["Er is geen account, geen telemetrie en geen webweergave. Lyn gaat online als je naar "
                    "updates zoekt, en verder alleen als je het symbolen van je projectwebsites laat ophalen.",
                    "Lyn is gratis onder de MIT-licentie en heeft geen betaalde versie. Peter Theill maakte "
                    "het in Denemarken als zijn eigen terminal, en de broncode ligt klaar zodat jij er de "
                    "jouwe van kunt maken."],
        "private_link": "Lees het privacybeleid",
        "end_title": ["Rustig, snel,", "van jou"],
        "end_note": "Versie {version}, gratis, voor macOS 12 of nieuwer",
    },
    "faq_title": "Vragen en antwoorden",
    "faq": [
        ("Wat kost Lyn?", "Niets. Lyn is gratis en open source onder de MIT-licentie, zonder account en zonder "
                          "betaalde versie."),
        ("Op welke Macs werkt het?", "macOS 12 Monterey of nieuwer, op Apple Silicon en Intel. De app is ondertekend "
                                     "met een Developer ID en genotariseerd door Apple, dus hij opent zonder "
                                     "waarschuwing."),
        ("Hoe houd ik het up-to-date?", "Kies Lyn › Zoek naar updates…. Na jouw OK downloadt Lyn de nieuwe versie, "
                                        "controleert de handtekening, zet hem op zijn plek en herstart, en je shells "
                                        "blijven draaien. Met Homebrew doet brew upgrade --cask lyn hetzelfde."),
        ("Werkt mijn shellconfiguratie nog?", "Ja. Lyn start je login-shell met je eigen configuratie en past die niet "
                                              "aan. zsh krijgt het opdrachtjournaal en het kleuren van opdrachten "
                                              "zonder iets in te stellen, fish 4 werkt vanzelf, en bash heeft één regel "
                                              "in .bashrc nodig (zie Support)."),
        ("Werkt het met Claude Code?", "Ja. Claude Code krijgt zijn eigen icoon in het tabblad en het paneel, "
                                       "Shift-Return werkt via het Kitty-toetsenbordprotocol, en Lyn maakt van "
                                       "Claudes verzoeken om aandacht macOS-meldingen."),
        ("Wat ontbreekt er nog?", "Lyn is versie 0.5 en gedraagt zich ook zo. Kitty-graphics en Sixel-afbeeldingen "
                                  "zitten er nog niet in, en schrift van rechts naar links en andere complexe schriften "
                                  "hebben nog werk nodig."),
        ("Wie maakt het?", "Peter Theill, in Denemarken, als zijn eigen dagelijkse terminal. Lyn is onderdeel van "
                           "Lokal, kleine apps die je gegevens op je apparaat houden."),
    ],
    "faq_more": f'Iets anders? Kijk bij <a href="/support">Support</a> of open een issue op '
                f'<a href="{REPO}/issues">GitHub</a>.',
    "footer_tagline": "Een rustige, snelle terminal voor de Mac.",
    "privacy_seo_title": "Privacybeleid van Lyn – geen account, telemetrie of netwerk",
    "privacy_seo_description": "Lyn verzamelt niets: geen account, geen analytics en geen netwerkverzoeken behalve die waar je zelf "
                               "om vraagt. Wat het bewaart, blijft op je Mac.",
    "privacy_title": "Privacybeleid",
    "privacy_lead": "Kort gezegd: Lyn verzamelt niets over jou. Er is geen account, geen telemetrie en geen eigen "
                    "server.",
    "privacy_body": [
        ("Wat Lyn over het netwerk verstuurt", [
            "Uit zichzelf niets. Als je Lyn › Zoek naar updates… kiest, vraagt Lyn GitHub om de nieuwste release "
            "en downloadt die na jouw OK van GitHub. Zolang je de optie hieronder niet inschakelt, is dat de "
            "enige verbinding die Lyn maakt, en de <a "
            "href=\"https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement\">privacyverklaring</a>"
            " van GitHub is erop van toepassing.",
            "‘Symbolen van projectwebsites’ (Instellingen › Algemeen) staat uit tot je het inschakelt. Staat het "
            "aan en open je een projectmap zonder symbool, dan downloadt Lyn er een van de website die in de "
            "projectbestanden staat en bewaart een kopie op je Mac. Die website ziet je IP-adres, zoals bij elk "
            "bezoek. Als je een ontwikkelserver draait, kan Lyn die om zijn symbool vragen; dat verzoek blijft op"
            " je Mac.",
            "De programma’s die je in Lyn draait, maken hun eigen verbindingen. Lyn ziet ze niet, logt ze niet en "
            "stuurt ze niet door; het tekent alleen de tekst die ze laten zien.",
        ]),
        ("Wat op je Mac blijft", [
            "Je instellingen, de bewaarde werkruimte (tabbladen, namen, kleuren, splitsingen en mappen), de "
            "shellintegratiebestanden van Lyn en programma-iconen die je toevoegt, staan in "
            "~/Library/Application Support/Lyn.",
            "Het opdrachtjournaal en de uitvoer die het vastlegt, staan alleen in het geheugen, per paneel, en zijn "
            "weg als het paneel sluit of Lyn stopt.",
            "De shellhelper, lyn-host, houdt de laatste 4 MB uitvoer van elke shell in het geheugen, zodat een "
            "heropende Lyn die weer kan tonen. Een shell waar binnen 10 minuten niemand opnieuw verbinding mee maakt, "
            "wordt beëindigd, en zijn uitvoer ook.",
            "Je shell houdt misschien zijn eigen geschiedenis bij, zoals in elke terminal.",
        ]),
        ("Hoe Lyn beschermd is", [
            "Lyn is ondertekend met een Apple Developer ID en genotariseerd door Apple, zodat je Mac kan controleren "
            "dat het de app is die wij hebben gemaakt en dat niemand hem heeft veranderd.",
            "lyn-host bedient alleen je eigen Lyn: dezelfde gebruiker op de Mac, en een proces waarvan macOS bevestigt "
            "dat het door de ontwikkelaar van Lyn is ondertekend met de bundel-ID van Lyn. Geen ander programma kan er "
            "shells mee starten.",
            "Een update wordt alleen geïnstalleerd als die door de ontwikkelaar van Lyn is ondertekend en door "
            "Gatekeeper wordt geaccepteerd.",
            "macOS vraagt het je voordat programma’s in Lyn bij beschermde mappen, de camera, de microfoon of andere "
            "apps kunnen, en jij beslist.",
            f"Vind je een beveiligingsprobleem, schrijf dan naar {M}.",
        ]),
        ("Downloads", [
            "Lyn wordt gedownload van GitHub, direct of via Homebrew, onder hun eigen voorwaarden. GitHub telt hoe "
            "vaak een releasebestand wordt gedownload, zonder ons te vertellen wie het heeft gedownload.",
        ]),
        ("Deze website", [
            "Deze website plaatst geen cookies en heeft geen analytics of tracking. Hij wordt geleverd door "
            "Cloudflare.",
        ]),
        ("Contact", [f"Vragen over privacy kun je sturen naar {M}."]),
    ],
    "support_seo_title": "Support voor Lyn – hulp bij de gratis terminal voor de Mac",
    "support_seo_description": "Hulp bij Lyn voor de Mac: maptoegang, bash-integratie, iconen, meldingen van "
                               "Claude Code, lettertypen, de Option-toets en waar Lyn zijn bestanden bewaart.",
    "support_title": "Support",
    "support_lead": f'Lyn is open source, dus vragen en bugs meld je het best als issue op '
                    f'<a href="{REPO}/issues">GitHub</a>, waar anderen het antwoord ook kunnen vinden. Je kunt ook '
                    f'mailen naar {M}.',
    "contact_issues": "Bugs, vragen en ideeën",
    "contact_mail": "Alles wat je liever niet openbaar zet",
    "support_faq": [
        ("macOS vraagt of Lyn een map mag openen", [
            "Programma’s die je in Lyn draait, vragen via Lyn om beschermde mappen, dus noemt macOS Lyn. Kies ‘Sta "
            "toe’ voor de mappen waarin je werkt. Je kunt het later wijzigen in Systeeminstellingen › Privacy en "
            "beveiliging › Bestanden en mappen."]),
        ("Het opdrachtjournaal in bash", [
            "zsh heeft niets nodig en fish 4 werkt vanzelf. Voor bash zet je deze regel in ~/.bashrc:",
            "<code>[[ $TERM_PROGRAM == Lyn ]] &amp;&amp; source \"$HOME/Library/Application Support/Lyn/shell/lyn.bash\"</code>"]),
        ("Een programma een icoon geven", [
            "Lyn neemt het icoon van de app waarin een programma zit, of van een geïnstalleerde app met de naam van "
            "het programma. Voor al het andere zet je een PNG met de naam van het programma (bijvoorbeeld "
            "<code>htop.png</code>) in ~/Library/Application Support/Lyn/icons. Het verschijnt nadat je Lyn opnieuw "
            "hebt gestart."]),
        ("Meldingen van Claude Code", [
            "Kies in Claude Code /config › notifications › iTerm2 (OSC 9). Lyn toont dan een macOS-melding als Claude "
            "je nodig heeft in een paneel waar je niet naar kijkt, en een klik erop brengt je erheen."]),
        ("Het lettertype wijzigen", [
            "Voeg <code>font_family = \"JetBrains Mono\"</code> (of een andere geïnstalleerde lettertypefamilie) toe "
            "aan ~/Library/Application Support/Lyn/config.toml. Lyn gebruikt Menlo als het het lettertype niet kan "
            "vinden. De tekstgrootte wijzig je met ⌘+ en ⌘−."]),
        ("De Option-toets als Meta", [
            "Open Instellingen (⌘,) en zet ‘Gebruik Option als Alt’ aan onder Toetsenbord als je Meta-sneltoetsen "
            "gebruikt in Emacs of je shell."]),
        ("Waar zijn mijn shells gebleven?", [
            "Nadat Lyn is gestopt, bewaart de helper je shells 10 minuten. Open Lyn binnen die tijd en elk paneel komt "
            "terug zoals het was; daarna beginnen panelen opnieuw in hun bewaarde mappen."]),
    ],
    "notfound_title": "Pagina niet gevonden",
    "notfound_text": "De pagina die je zoekt, is verhuisd of heeft nooit bestaan.",
    "notfound_home": "Naar de voorpagina",
}
