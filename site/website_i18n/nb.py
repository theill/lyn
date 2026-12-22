# Norwegian Bokmål website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO
# come from build_website.
T = {
    "lang": "nb", "locale": "nb_NO", "prefix": "/nb/",
    "title": "Lyn – en rolig, rask terminal for Mac med åpen kildekode",
    "description": "Lyn er en gratis terminal for macOS med åpen kildekode, skrevet i Rust: programmenes egne ikoner i "
                   "faner og paneler, skall som overlever omstart, ingen konto.",
    "og_tagline": "En rolig, rask terminal for Mac.",
    "nav": [("#funksjoner", "Funksjoner"), ("#personvern", "Personvern"), ("#sporsmal", "Spørsmål")],
    "support": "Støtte", "privacy": "Personvern", "nav_label": "Hovedmeny", "lang_label": "Språk",
    "github": "GitHub",
    "field": {
        "title_lines": ["Lyn uten", "torden."],
        "lead": "Lyn er en terminal for Mac. Den svarer på 27 mikrosekunder, holder skallene dine i gang når "
                "den avsluttes, og er helt stille om begge deler.",
        "download": "Last ned for Mac",
        "brew": "Kopier Homebrew-kommandoen",
        "brew_done": "Kommandoen er kopiert",
        "quit": "Avslutt Lyn",
        "open": "Åpne Lyn",
        "closed": "Lyn er avsluttet. Alle tre skallene kjører fortsatt, og utviklingsserveren svarer som før.",
        "closed_one": "Lyn er avsluttet. Alle tre skallene kjører fortsatt, og utviklingsserveren har besvart"
                      " 1 forespørsel til.",
        "closed_many": "Lyn er avsluttet. Alle tre skallene kjører fortsatt, og utviklingsserveren har "
                       "besvart {n} forespørsler til.",
        "word": "Sent i august kan det lyne over kornet uten at du hører torden. Kornmo heter det på norsk, "
                "kornmod på dansk. Uværet er så langt unna at bare lyset når fram. Slik er Lyn ment: rask, og"
                " helt stille.",
        "survive_title": "Avslutt. Åpne igjen. Kjører fortsatt.",
        "survive": ["En liten hjelper holder skallene dine i live når Lyn avsluttes, krasjer eller "
                    "oppdateres. Åpne Lyn igjen innen ti minutter, så er hvert panel tilbake med utdataene "
                    "sine: vim, utviklingsserveren og agenten du forlot midt i en setning.",
                    "Faner, navn, farger, delinger og mapper kommer også tilbake. Lagre et vindu som en "
                    "arbeidsområdefil, og commit den sammen med prosjektet ditt."],
        "icons_title": "Se hva som kjører hvor",
        "icons_text": "Hver fane og hvert panel bærer ikonet til programmet som kjører der. Del en fane, så "
                      "viser den ett kort per panel. Her er {shown} av de {total} innebygde ikonene. Ved "
                      "ledeteksten bruker Lyn prosjektets eget.",
        "icons_label": "Skriv en kommando, eller velg et ikon",
        "fast_title": "Svaret er der før lyden har flyttet seg en centimeter",
        "fast_text": "Programmer spør terminalen om noe hele dagen: hvor er markøren, hvilken farge er dette."
                     " Lyn svarer på 27 mikrosekunder. På den tiden kommer tordenen 9 millimeter. Så langt "
                     "kommer den mens hver terminal tenker.",
        "fast_chart": "Så langt kommer lyden før hver terminal svarer",
        "fast_bars": [("Lyn, 27 µs", "9 mm"), ("Ghostty, 44 µs", "15 mm"), ("Rex, 47 µs", "16 mm")],
        "fast_notes": ["Fra oppstart til et skall som er klart til at du kan skrive, går det 141 "
                       "millisekunder.",
                       "Å skrive ut 20 000 linjer ender uavgjort. Alle tre er ferdige innenfor 3 "
                       "millisekunder av hverandre.",
                       "Medianer, med de tre på omgang på den samme Macen."],
        "fast_link": "Slik ble det målt, med rådataene",
        "look_title": ["Mørk i skumringen,", "lys om morgenen"],
        "look_text": "Lyn følger Macen mellom lys og mørk modus, eller blir på den du velger.",
        "look_drag": "Dra over åkeren.",
        "look_label": "Sammenlign mørk og lys modus",
        "look_light": "Lyn med tre faner i en avrundet list og tre paneler: en git-logg, vim med sin egen "
                      "mørke bakgrunn og en testkjøring",
        "look_dark": "Det samme Lyn-vinduet i mørk modus",
        "sync_title": "Skriv én gang, kjør i alle paneler",
        "sync_text": "Trykk ⌘⇧I, så går det du skriver, til alle panelene i fanen til du trykker igjen. Prøv:"
                     " klikk på et panel og skriv.",
        "synced": "Synk",
        "sync_label": "Kommando for {folder}",
        "more": [("Få en ny vurdering",
                  "⌘⇧E tar svaret i ett panel og gir det til agenten i et annet, med spørsmål om det stemmer."),
                 ("Ta et panel og flytt det",
                  "Dra et panel i topplinjen for å bytte plass med et annet, feste det på én side eller gi "
                  "det en hel kolonne.")],
        "just_title": "Det en terminal bare skal klare",
        "just": ["Bilder i teksten og farge-emoji, flagg og 👩‍💻 inkludert",
                 "Kitty-tastaturprotokollen, så Skift-Retur kommer fram til Claude Code",
                 "En kommandologg med resultatet av hver kommando og hvor lang tid den tok",
                 "En varsling når en lang kommando blir ferdig i et panel du ikke ser",
                 "Søk som finner treff på tvers av brutte linjer og i hele historikken",
                 "Kommandoer blir grønne mens du skriver dem, så snart zsh kan kjøre dem",
                 "Bracketed paste, med forhåndsvisning før du limer inn flere linjer",
                 "Tolv språk, norsk bokmål er ett av dem"],
        "keys_title": "Alt fra tastaturet",
        "keys": [("⌘ T", "Ny fane"),
                 ("⌘ D", "Del til høyre"),
                 ("⌘ ⇧ D", "Del nedover"),
                 ("⌘ ⇧ ↩", "Zoom et panel"),
                 ("⌘ P", "Kommandopalett"),
                 ("⌘ F", "Søk i historikken"),
                 ("⌘ G", "Git-panel"),
                 ("⌘ ⇧ H", "Kommandologg")],
        "private_title": ["Ingenting forlater", "Macen din"],
        "private": ["Det er ingen konto, ingen telemetri og ingen nettvisning. Lyn går på nettet når du ser "
                    "etter oppdateringer, og ellers bare hvis du lar den hente symboler fra nettstedene til "
                    "prosjektene dine.",
                    "Lyn er gratis under MIT-lisensen og har ingen betalt versjon. Peter Theill laget den i "
                    "Danmark som sin egen terminal, og kildekoden ligger der så du kan gjøre den til din."],
        "private_link": "Les personvernerklæringen",
        "end_title": ["Rolig, rask,", "din"],
        "end_note": "Versjon {version}, gratis, for macOS 12 eller nyere",
    },
    "faq_title": "Spørsmål og svar",
    "faq": [
        ("Hva koster Lyn?", "Ingenting. Lyn er gratis og har åpen kildekode under MIT-lisensen, uten konto og uten "
                            "betalt versjon."),
        ("Hvilke Mac-maskiner kjører den på?", "macOS 12 Monterey eller nyere, på Apple Silicon og Intel. Appen er "
                                               "signert med Developer ID og notarisert av Apple, så den åpnes uten "
                                               "advarsel."),
        ("Hvordan holder jeg den oppdatert?", "Velg Lyn › Se etter oppdateringer…. Lyn laster ned den nye versjonen når du "
                                              "sier ok, kontrollerer signaturen, bytter den inn og starter på nytt, og "
                                              "skallene dine fortsetter å kjøre. Med Homebrew gjør brew upgrade --cask "
                                              "lyn det samme."),
        ("Virker skalloppsettet mitt fortsatt?", "Ja. Lyn starter innloggingsskallet ditt med din egen konfigurasjon og "
                                                 "endrer det ikke. zsh får kommandologgen og fargede kommandoer uten "
                                                 "oppsett, fish 4 virker av seg selv, og bash trenger én linje i "
                                                 ".bashrc (se Støtte)."),
        ("Virker den med Claude Code?", "Ja. Claude Code får sitt eget ikon i fanen og panelet, Skift-Retur virker "
                                        "gjennom Kitty-tastaturprotokollen, og Lyn gjør Claudes forespørsler om "
                                        "oppmerksomhet om til varslinger i macOS."),
        ("Hva mangler?", "Lyn er versjon 0.5 og oppfører seg deretter. Kitty-grafikk og Sixel-bilder er ikke på plass "
                         "ennå, og høyre-til-venstre og andre komplekse skriftsystemer trenger arbeid."),
        ("Hvem lager den?", "Peter Theill, i Danmark, som sin egen terminal til hverdags. Lyn er en del av Lokal, små "
                            "apper som holder dataene dine på enheten din."),
    ],
    "faq_more": f'Noe annet? Se <a href="/support">Støtte</a>, eller opprett en sak på <a href="{REPO}/issues">GitHub</a>.',
    "footer_tagline": "En rolig, rask terminal for Mac.",
    "privacy_seo_title": "Personvern i Lyn – ingen konto, telemetri eller nettverk",
    "privacy_seo_description": "Lyn samler ikke inn noe: ingen konto, ingen statistikk og ingen nettverkskall utenom dem du selv ber"
                               " om. Det den lagrer, blir på Macen.",
    "privacy_title": "Personvernerklæring",
    "privacy_lead": "Kort sagt: Lyn samler ikke inn noe om deg. Den har ingen konto, ingen telemetri og ingen egen "
                    "server.",
    "privacy_body": [
        ("Hva Lyn sender over nettverket", [
            "Ingenting av seg selv. Når du velger Lyn › Se etter oppdateringer…, spør Lyn GitHub om den nyeste "
            "utgivelsen og laster den ned fra GitHub når du sier ok. Med mindre du slår på valget nedenfor, er "
            "det den eneste tilkoblingen Lyn gjør, og GitHubs <a "
            "href=\"https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement\">personvernerklæring</a>"
            " gjelder for den.",
            "Symboler fra prosjekters nettsteder (Innstillinger › Generelt) er av til du slår det på. Når det er "
            "på og du åpner en prosjektmappe uten symbol, laster Lyn ned et fra nettstedet som står i prosjektets"
            " filer, og beholder en kopi på Macen. Nettstedet ser IP-adressen din, som ved ethvert besøk. Når du "
            "kjører en utviklingsserver, kan Lyn spørre den om symbolet dens; den forespørselen blir på Macen.",
            "Programmene du kjører i Lyn, gjør sine egne tilkoblinger. Lyn ser, logger eller videresender dem ikke; "
            "den tegner bare teksten de skriver ut.",
        ]),
        ("Det som blir på Macen", [
            "Innstillingene dine, det lagrede arbeidsområdet (faner, navn, farger, delinger og mapper), Lyns filer for "
            "skallintegrasjon og programikonene du legger til, lagres i ~/Library/Application Support/Lyn.",
            "Kommandologgen og utdataene den fanger opp, finnes bare i minnet, per panel, og forsvinner når panelet "
            "lukkes eller Lyn avsluttes.",
            "Skallhjelperen, lyn-host, holder de siste 4 MB av utdataene fra hvert skall i minnet, så en Lyn som åpnes "
            "igjen, kan vise dem. Et skall som ingen kobler seg til igjen innen 10 minutter, avsluttes, og utdataene "
            "med det.",
            "Skallet ditt kan føre sin egen historikk, slik det gjør i alle terminaler.",
        ]),
        ("Slik er Lyn beskyttet", [
            "Lyn er signert med en Apple Developer ID og notarisert av Apple, så Macen kan kontrollere at det er appen "
            "vi har laget, og at ingen har endret den.",
            "lyn-host betjener bare din egen Lyn: den samme brukeren på Macen, og en prosess som macOS bekrefter er "
            "signert av Lyns utvikler med Lyns bundle-ID. Ingen andre programmer kan starte skall gjennom den.",
            "En oppdatering installeres bare hvis den er signert av Lyns utvikler og godkjent av Gatekeeper.",
            "macOS spør deg før programmer i Lyn får tilgang til beskyttede mapper, kameraet, mikrofonen eller andre "
            "apper, og du bestemmer.",
            f"Hvis du finner et sikkerhetsproblem, skriv til {M}.",
        ]),
        ("Nedlastinger", [
            "Lyn lastes ned fra GitHub, direkte eller via Homebrew, under deres egne vilkår. GitHub teller hvor ofte en "
            "utgivelsesfil lastes ned, uten å fortelle oss hvem som lastet den ned.",
        ]),
        ("Dette nettstedet", [
            "Dette nettstedet setter ingen informasjonskapsler og har ingen statistikk eller sporing. Det leveres av "
            "Cloudflare.",
        ]),
        ("Kontakt", [f"Spørsmål om personvern kan sendes til {M}."]),
    ],
    "support_seo_title": "Lyn støtte – hjelp med Mac-terminalen med åpen kildekode",
    "support_seo_description": "Hjelp med Lyn for Mac: tilgang til mapper, bash-integrasjon, programikoner, varslinger "
                               "fra Claude Code, skrifter, Option-tasten og hvor Lyn lagrer filene sine.",
    "support_title": "Støtte",
    "support_lead": f'Lyn har åpen kildekode, så spørsmål og feil tas best opp på '
                    f'<a href="{REPO}/issues">GitHub Issues</a>, der andre også kan finne svaret. Du kan også sende '
                    f'e-post til {M}.',
    "contact_issues": "Feil, spørsmål og ideer",
    "contact_mail": "Det du helst ikke vil skrive offentlig",
    "support_faq": [
        ("macOS spør om Lyn kan åpne en mappe", [
            "Programmer du kjører i Lyn, ber om tilgang til beskyttede mapper gjennom Lyn, så macOS nevner Lyn. Velg "
            "Tillat for mappene du jobber i. Du kan endre det senere under Systeminnstillinger › Personvern og "
            "sikkerhet › Filer og mapper."]),
        ("Kommandologgen i bash", [
            "zsh trenger ikke oppsett, og fish 4 virker av seg selv. For bash legger du til denne linjen i ~/.bashrc:",
            "<code>[[ $TERM_PROGRAM == Lyn ]] &amp;&amp; source \"$HOME/Library/Application Support/Lyn/shell/lyn.bash\"</code>"]),
        ("Gi et program et ikon", [
            "Lyn bruker ikonet til appen et program ligger i, eller til en installert app med programmets navn. For alt "
            "annet legger du en PNG med programmets navn (for eksempel <code>htop.png</code>) i "
            "~/Library/Application Support/Lyn/icons. Det vises når du har startet Lyn på nytt."]),
        ("Varslinger fra Claude Code", [
            "I Claude Code velger du /config › notifications › iTerm2 (OSC 9). Da sender Lyn en varsling i macOS når "
            "Claude trenger deg i et panel du ikke ser på, og et klikk på den tar deg dit."]),
        ("Bytte skrift", [
            "Legg til <code>font_family = \"JetBrains Mono\"</code> (eller en annen installert skriftfamilie) i "
            "~/Library/Application Support/Lyn/config.toml. Lyn bruker Menlo når den ikke finner skriften. "
            "Tekststørrelsen endrer du med ⌘+ og ⌘−."]),
        ("Option-tasten som Meta", [
            "Åpne Innstillinger (⌘,) og slå på «Bruk Option som Alt» under Tastatur hvis du bruker Meta-snarveier i Emacs eller "
            "skallet."]),
        ("Hvor ble det av skallene mine?", [
            "Etter at Lyn er avsluttet, tar hjelperen vare på skallene dine i 10 minutter. Åpne Lyn innen den tiden, så "
            "kommer hvert panel tilbake som det var; etter det starter panelene på nytt i de lagrede mappene sine."]),
    ],
    "notfound_title": "Fant ikke siden",
    "notfound_text": "Siden du leter etter, er flyttet eller har aldri eksistert.",
    "notfound_home": "Til forsiden",
}
