# Dutch website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come from build_website.
T = {
    "lang": "nl", "locale": "nl_NL", "prefix": "/nl/",
    "title": "Lyn – een rustige, snelle terminal voor de Mac, open source",
    "description": "Lyn is een gratis opensourceterminal voor macOS in Rust: echte programma-iconen in tabbladen en "
                   "panelen, shells die een herstart overleven, geen telemetrie.",
    "og_tagline": "Een rustige, snelle terminal voor de Mac.",
    "og_lines": ["Een rustige, snelle", "terminal voor de Mac."],
    "nav": [("#functies", "Functies"), ("#privacy", "Privacy"), ("#vragen", "Vragen")],
    "support": "Support", "privacy": "Privacy", "nav_label": "Hoofdmenu", "lang_label": "Taal",
    "github": "GitHub",
    "eyebrow": "Voor de Mac · Open source",
    "promise": "Een rustige, snelle terminal.",
    "lead": "Lyn houdt het venster rustig en zet voorop wat erin draait. Elk tabblad en elk paneel toont het echte "
            "icoon van zijn programma, je shells blijven draaien als Lyn stopt, en niets verlaat je Mac. Lyn is Deens "
            "voor bliksem.",
    "download": "Download voor de Mac", "download_sub": "Gratis · versie {version}",
    "source": "Bekijk de broncode", "source_sub": "MIT-licentie, op GitHub",
    "or_brew": "Of met Homebrew",
    "copy": "Kopieer", "copied": "Gekopieerd",
    "requirements": "macOS 12 of nieuwer · Apple Silicon en Intel · ondertekend en genotariseerd door Apple",
    "shot_alt": {
        "hero-light": "Lyn met drie tabbladen in een afgeronde balk en drie panelen: een git log, vim met zijn eigen "
                      "donkere achtergrond, en een testrun",
        "hero-dark": "Hetzelfde Lyn-venster in donkere weergave",
        "agents": "Claude Code in één paneel, met het icoon van Claude in het tabblad en de paneelkop; een afbeelding "
                  "en kleuremoji in het andere",
        "quit": "Lyn vraagt ‘Lyn stoppen?’: er draait nog een opdracht, en Lyn bewaart je shells tien minuten nadat het "
                "is gestopt",
    },
    "icons_kicker": "Tabbladen en panelen",
    "icons_title": "Zie wat waar draait.",
    "icons_text": "Elk tabblad heet naar wat erin draait en draagt het eigen icoon van dat programma. Start claude en je "
                  "krijgt dat van Claude; een tabblad met drie panelen waaiert uit in drie kleine kaartjes, één per "
                  "paneel.",
    "icons_points": ["Iconen komen uit de app van het programma, of uit een PNG die je in de iconenmap van Lyn zet",
                     "Elk paneel is een afgeronde kaart met een kop om te splitsen, in te zoomen en te sluiten",
                     "Panelen zonder focus zijn vervaagd, zodat het paneel waarin je typt opvalt",
                     "Splitsingen blijven gelijk tot je zelf een scheidingslijn versleept, tot 32 panelen per tabblad"],
    "survive_kicker": "Shells blijven",
    "survive_title": "Afsluiten. Heropenen. Draait nog.",
    "survive_text": "Een kleine helper houdt je shells draaiende als Lyn stopt, crasht of wordt bijgewerkt. Open Lyn "
                    "opnieuw en elk paneel is terug met zijn uitvoer: vim, je dev-server en de agent die je midden in "
                    "een zin achterliet, staan waar ze stonden.",
    "survive_points": ["Tabbladen, namen, kleuren, splitsingen en mappen komen vanzelf terug",
                       "De laatste 4 MB uitvoer van elke shell is weer te zien",
                       "Een update herstart Lyn zonder ook maar één shell te beëindigen",
                       "Bewaar een venster als werkruimtebestand en commit het bij je project"],
    "fast_kicker": "Snel, en gemeten",
    "fast_title": "Geschreven in Rust, getekend met Metal.",
    "fast_text": "Lyn leest je shell op een eigen thread, tekent alleen wat er veranderd is, en beantwoordt de vragen "
                 "van een programma vanaf de thread die ze las. Met Lyn, Ghostty en Rex om beurten op dezelfde Mac "
                 "zijn dit de medianen.",
    "stats": [("27 µs", "om de vraag van een programma aan de terminal te beantwoorden. Ghostty deed er 44 µs over, "
                        "Rex 47 µs."),
              ("141 ms", "van starten tot een shell waarin je kunt typen."),
              ("Gelijk", "bij het printen van 20.000 regels: alle drie binnen 3 ms van elkaar.")],
    "fast_link": "Hoe er gemeten is, met de ruwe cijfers",
    "look_kicker": "Licht en donker",
    "look_title": "Programma’s bepalen de kleur.",
    "look_text": "Lyn volgt je Mac tussen licht en donker, of blijft bij wat jij kiest. Een programma dat het hele "
                 "paneel vult en zijn eigen achtergrond tekent, zoals vim met een donker kleurenschema, kleurt er zijn "
                 "hele kaart mee, kop en al.",
    "look_points": ["San Francisco voor de interface, Menlo of elk lettertype dat je noemt voor de terminal",
                    "Zes rustige kleuren om een tabblad te markeren, en verder niets dat schreeuwt",
                    "Native instellingen en een native menubalk met elke opdracht erin"],
    "keys_kicker": "Toetsenbord eerst",
    "keys_title": "Alles zit één sneltoets ver.",
    "keys": [(["⌘", "T"], "Nieuw tabblad"), (["⌘", "D"], "Rechts splitsen"), (["⌘", "⇧", "D"], "Onder splitsen"),
             (["⌘", "⇧", "↩"], "Paneel inzoomen"), (["⌘", "P"], "Opdrachtpalet"), (["⌘", "F"], "Scrollback doorzoeken"),
             (["⌘", "G"], "Git-paneel"), (["⌘", "⇧", "H"], "Opdrachtjournaal")],
    "more_kicker": "Verder nog",
    "more_title": "Wat een terminal gewoon moet kunnen.",
    "more_points": ["Afbeeldingen in de tekst en kleuremoji, vlaggen en 👩‍💻 inbegrepen",
                    "Het Kitty-toetsenbordprotocol, zodat Shift-Return bij Claude Code aankomt",
                    "Een opdrachtjournaal met het resultaat van elke opdracht en hoe lang die duurde",
                    "Een melding als een lange opdracht klaar is in een paneel dat je niet ziet",
                    "Zoeken dat treffers vindt over afgebroken regels heen en in de hele scrollback",
                    "Meer dan één venster; verplaats een tabblad naar een nieuw venster, shells en al",
                    "Sleep bestanden op het venster om hun paden te typen",
                    "Opdrachten worden groen terwijl je typt, zodra zsh ze kan uitvoeren",
                    "Bracketed paste, met een voorbeeld voordat je meerdere regels plakt"],
    "private_kicker": "Privacy",
    "private_title": "Geen account. Geen telemetrie. Geen netwerk.",
    "private_text": "Lyn doet uit zichzelf geen netwerkverzoeken. Het vraagt GitHub om een nieuwere versie als je ‘Zoek "
                    "naar updates’ kiest, en gaat verder alleen online als je het symbolen van je projectwebsites laat "
                    "ophalen. Wat je typt en wat je programma’s laten zien, blijft tussen jou en hen.",
    "private_facts": ["Geen account, geen analytics, geen webviews",
                      "Het opdrachtjournaal staat in het geheugen en verdwijnt als het paneel sluit",
                      "De shellhelper antwoordt alleen een Lyn dat door de ontwikkelaar van Lyn is ondertekend",
                      "Updates worden getoetst aan de handtekening van Lyn en aan Gatekeeper voordat ze worden "
                      "geïnstalleerd"],
    "private_link": "Lees het privacybeleid",
    "price_title": "Een terminal, geen abonnement.",
    "price_lines": ["Lyn is gratis, en open source.",
                    "Geen account, geen betaalde versie, niets dat voor later wordt achtergehouden. De code staat onder "
                    "MIT-licentie op GitHub, en alles erin is wat er op je Mac draait."],
    "selfware_title": "Gemaakt voor één persoon. Aan jou om uit elkaar te halen.",
    "selfware_text": "Lyn begon als Peters eigen terminal, gevormd naar hoe hij werkt, en was twee uur na de eerste "
                     "regel zijn dagelijkse terminal. Hij noemt het selfware: software voor jezelf. Het is open source, "
                     "zodat je er je eigen versie van kunt bouwen: issues en pull requests zijn welkom, en een fork "
                     "ook.",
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
    "cta_title": "Rustig, snel, van jou.",
    "cta_text": "Gratis · Open source · Niets verlaat je Mac.",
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
