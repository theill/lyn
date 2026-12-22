# Norwegian Bokmål website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO
# come from build_website.
T = {
    "lang": "nb", "locale": "nb_NO", "prefix": "/nb/",
    "title": "Lyn – en rolig, rask terminal for Mac med åpen kildekode",
    "description": "Lyn er en gratis terminal for macOS med åpen kildekode, skrevet i Rust: programmenes egne ikoner i "
                   "faner og paneler, skall som overlever omstart, ingen konto.",
    "og_tagline": "En rolig, rask terminal for Mac.",
    "og_lines": ["En rolig, rask", "terminal for Mac."],
    "nav": [("#funksjoner", "Funksjoner"), ("#personvern", "Personvern"), ("#sporsmal", "Spørsmål")],
    "support": "Støtte", "privacy": "Personvern", "nav_label": "Hovedmeny", "lang_label": "Språk",
    "github": "GitHub",
    "eyebrow": "For Mac · Åpen kildekode",
    "promise": "En rolig, rask terminal.",
    "lead": "Lyn holder vinduet rolig og setter det som kjører i det, først. Hver fane og hvert panel viser "
            "programmets eget ikon, skallene dine fortsetter å kjøre når Lyn avsluttes, og ingenting forlater Macen. "
            "Lyn betyr det samme på dansk som på norsk.",
    "download": "Last ned for Mac", "download_sub": "Gratis · versjon {version}",
    "source": "Se kildekoden", "source_sub": "MIT-lisens, på GitHub",
    "or_brew": "Eller med Homebrew",
    "copy": "Kopier", "copied": "Kopiert",
    "requirements": "macOS 12 eller nyere · Apple Silicon og Intel · signert og notarisert av Apple",
    "shot_alt": {
        "hero-light": "Lyn med tre faner i en avrundet list og tre paneler: en git-logg, vim med sin egen mørke "
                      "bakgrunn og en testkjøring",
        "hero-dark": "Det samme Lyn-vinduet i mørk modus",
        "agents": "Claude Code i det ene panelet med Claudes ikon i fanen og panelets topplinje; et bilde og "
                  "farge-emoji i det andre",
        "quit": "Lyn spør «Avslutte Lyn?»: en kommando kjører fortsatt, og Lyn tar vare på skallene dine i ti minutter "
                "etter at det er avsluttet",
    },
    "icons_kicker": "Faner og paneler",
    "icons_title": "Se hva som kjører hvor.",
    "icons_text": "Hver fane heter det som kjører i den, og har programmets eget ikon. Kjør claude, så får du Claudes. "
                  "En fane med tre paneler viser tre små kort, ett per panel.",
    "icons_points": ["Ikonene kommer fra programmets app, eller fra en PNG du legger i Lyns ikonmappe",
                     "Hvert panel er et avrundet kort med en topplinje der du deler, zoomer og lukker det",
                     "Paneler uten fokus er dempet, så det du skriver i, skiller seg ut",
                     "Delingene holder seg like store til du selv drar i en skillelinje, opptil 32 paneler per fane"],
    "survive_kicker": "Skallene overlever",
    "survive_title": "Avslutt. Åpne igjen. Kjører fortsatt.",
    "survive_text": "En liten hjelper holder skallene dine i gang når Lyn avsluttes, krasjer eller oppdateres. Åpne Lyn "
                    "igjen, så er hvert panel tilbake med utdataene sine: vim, utviklingsserveren din og agenten du "
                    "forlot midt i en setning, er der de var.",
    "survive_points": ["Faner, navn, farger, delinger og mapper kommer tilbake av seg selv",
                       "De siste 4 MB av utdataene fra hvert skall vises igjen",
                       "En oppdatering starter Lyn på nytt uten å avslutte ett eneste skall",
                       "Lagre et vindu som en arbeidsområdefil, og commit den sammen med prosjektet ditt"],
    "fast_kicker": "Rask, og målt",
    "fast_title": "Skrevet i Rust, tegnet med Metal.",
    "fast_text": "Lyn leser skallet ditt i en egen tråd, tegner bare det som er endret, og svarer på et programs "
                 "spørsmål fra tråden som leste dem. Med Lyn, Ghostty og Rex på omgang på den samme Macen er dette "
                 "medianene.",
    "stats": [("27 µs", "for å svare på et programs spørsmål til terminalen. Ghostty brukte 44 µs, Rex 47 µs."),
              ("141 ms", "fra oppstart til et skall som er klart til at du kan skrive."),
              ("Uavgjort", "ved utskrift av 20 000 linjer: alle tre innenfor 3 ms av hverandre.")],
    "fast_link": "Slik ble det målt, med rådataene",
    "look_kicker": "Lys og mørk",
    "look_title": "Programmene bestemmer fargen.",
    "look_text": "Lyn følger Macen mellom lys og mørk modus, eller blir på den du velger. Et program i fullskjerm som "
                 "maler sin egen bakgrunn, som vim med et mørkt fargeskjema, fyller hele kortet sitt med den, "
                 "topplinjen også.",
    "look_points": ["San Francisco for grensesnittet, Menlo eller hvilken som helst skrift du vil, for terminalen",
                    "Seks rolige farger til å merke en fane, og ingenting annet som roper",
                    "Et ekte Mac-vindu for Innstillinger og en ekte menylinje med alle kommandoene"],
    "keys_kicker": "Tastaturet først",
    "keys_title": "Alt er en snarvei unna.",
    "keys": [(["⌘", "T"], "Ny fane"), (["⌘", "D"], "Del til høyre"), (["⌘", "⇧", "D"], "Del nedover"),
             (["⌘", "⇧", "↩"], "Zoom et panel"), (["⌘", "P"], "Kommandopalett"), (["⌘", "F"], "Søk i historikken"),
             (["⌘", "G"], "Git-panel"), (["⌘", "⇧", "H"], "Kommandologg")],
    "more_kicker": "Også med",
    "more_title": "Det en terminal bare skal klare.",
    "more_points": ["Bilder i teksten og farge-emoji, flagg og 👩‍💻 inkludert",
                    "Kitty-tastaturprotokollen, så Skift-Retur kommer fram til Claude Code",
                    "En kommandologg med resultatet av hver kommando og hvor lang tid den tok",
                    "En varsling når en lang kommando blir ferdig i et panel du ikke ser",
                    "Søk som finner treff på tvers av brutte linjer og i hele historikken",
                    "Flere vinduer; flytt en fane til et nytt, med skall og alt",
                    "Slipp filer på vinduet for å skrive inn banene deres",
                    "Kommandoer blir grønne mens du skriver dem, så snart zsh kan kjøre dem",
                    "Bracketed paste, med forhåndsvisning før du limer inn flere linjer"],
    "private_kicker": "Personvern",
    "private_title": "Ingen konto. Ingen telemetri. Intet nettverk.",
    "private_text": "Lyn gjør ingen nettverkskall på egen hånd. Den spør GitHub om en nyere versjon når du velger Se "
                    "etter oppdateringer, og går ellers bare på nettet hvis du lar den hente symboler fra nettstedene til"
                    " prosjektene dine. Det du skriver, og det programmene dine skriver ut, blir mellom deg og dem.",
    "private_facts": ["Ingen konto, ingen statistikk, ingen nettvisninger",
                      "Kommandologgen ligger i minnet og forsvinner når panelet lukkes",
                      "Skallhjelperen svarer bare en Lyn som er signert av Lyns utvikler",
                      "Oppdateringer kontrolleres mot Lyns signatur og Gatekeeper før de installeres"],
    "private_link": "Les personvernerklæringen",
    "price_title": "En terminal, ikke et abonnement.",
    "price_lines": ["Lyn er gratis og har åpen kildekode.",
                    "Ingen konto, ingen betalt versjon, ingenting holdt tilbake til senere. Koden ligger på GitHub "
                    "under MIT-lisensen, og alt i den er det som kjører på Macen din."],
    "selfware_title": "Laget for én person. Din å ta fra hverandre.",
    "selfware_text": "Lyn begynte som Peters egen terminal, formet etter hvordan han jobber, og var terminalen han brukte "
                     "hver dag to timer etter den første kodelinjen. Han kaller det selfware: programvare laget for seg "
                     "selv. Den har åpen kildekode, så du kan bygge din egen ut fra den. Issues og pull requests er "
                     "velkomne, og en fork er også velkommen.",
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
    "cta_title": "Rolig, rask, din.",
    "cta_text": "Gratis · Åpen kildekode · Ingenting forlater Macen.",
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
