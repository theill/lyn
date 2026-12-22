# Danish website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come
# from build_website.
T = {
    "lang": "da", "locale": "da_DK", "prefix": "/da/",
    "title": "Lyn – en stille, hurtig terminal til Mac med åben kildekode",
    "description": "Lyn er en gratis terminal til macOS med åben kildekode, skrevet i Rust: programmernes egne ikoner i "
                   "faner og ruder, shells, der overlever genstart, ingen konto.",
    "og_tagline": "En stille, hurtig terminal til Mac.",
    "og_lines": ["En stille, hurtig", "terminal til Mac."],
    "nav": [("#funktioner", "Funktioner"), ("#privatliv", "Privatliv"), ("#spoergsmaal", "Spørgsmål")],
    "support": "Support", "privacy": "Privatliv", "nav_label": "Hovedmenu", "lang_label": "Sprog",
    "github": "GitHub",
    "eyebrow": "Til Mac · Åben kildekode",
    "promise": "En stille, hurtig terminal.",
    "lead": "Lyn holder vinduet roligt og sætter det, der kører i det, først. Hver fane og rude viser sit programs "
            "eget ikon, dine shells kører videre, når Lyn lukkes, og intet forlader din Mac. Og ja, den er lige så "
            "hurtig, som navnet lover.",
    "download": "Hent til Mac", "download_sub": "Gratis · version {version}",
    "source": "Se kildekoden", "source_sub": "MIT-licens, på GitHub",
    "or_brew": "Eller med Homebrew",
    "copy": "Kopiér", "copied": "Kopieret",
    "requirements": "macOS 12 eller nyere · Apple Silicon og Intel · signeret og notariseret af Apple",
    "shot_alt": {
        "hero-light": "Lyn med tre faner i en afrundet bjælke og tre ruder: en git-log, vim med sin egen mørke "
                      "baggrund og en testkørsel",
        "hero-dark": "Det samme Lyn-vindue i mørkt udseende",
        "agents": "Claude Code i den ene rude med Claudes ikon i fanen og rudens top; et billede og farve-emoji i "
                  "den anden",
        "quit": "Lyn spørger »Slut Lyn?«: en kommando kører stadig, og Lyn beholder dine shells i ti minutter, "
                "efter den er lukket",
    },
    "icons_kicker": "Faner og ruder",
    "icons_title": "Se, hvad der kører hvor.",
    "icons_text": "Hver fane hedder det, der kører i den, og har programmets eget ikon. Kør claude, og du får Claudes. "
                  "En fane med tre ruder viser tre små kort, ét pr. rude.",
    "icons_points": ["Ikonerne kommer fra programmets app eller fra en PNG, du lægger i Lyns mappe med ikoner",
                     "Hver rude er et afrundet kort med en top, hvor du kan dele, zoome og lukke den",
                     "Ruder uden fokus er dæmpede, så den, du skriver i, træder frem",
                     "Opdelinger forbliver lige store, til du selv trækker i en skillelinje, op til 32 ruder pr. fane"],
    "survive_kicker": "Shells overlever",
    "survive_title": "Luk. Åbn igen. Kører stadig.",
    "survive_text": "En lille hjælper holder dine shells kørende, når Lyn lukkes, går ned eller opdateres. Åbn Lyn igen, "
                    "og hver rude er tilbage med sit output: vim, din udviklingsserver og den agent, du forlod midt i "
                    "en sætning, er, hvor de var.",
    "survive_points": ["Faner, navne, farver, opdelinger og mapper kommer tilbage af sig selv",
                       "De sidste 4 MB af hver shells output vises igen",
                       "En opdatering genstarter Lyn uden at afslutte en eneste shell",
                       "Gem et vindue som en arbejdsområdefil, og commit den sammen med dit projekt"],
    "fast_kicker": "Hurtig, og målt",
    "fast_title": "Skrevet i Rust, tegnet med Metal.",
    "fast_text": "Lyn læser din shell i sin egen tråd, tegner kun det, der har ændret sig, og svarer på et programs "
                 "spørgsmål fra den tråd, der læste dem. Med Lyn, Ghostty og Rex på skift på den samme Mac er dette "
                 "medianerne.",
    "stats": [("27 µs", "at svare på et programs spørgsmål til terminalen. Ghostty brugte 44 µs, Rex 47 µs."),
              ("141 ms", "fra start til en shell, der er klar til, at du skriver."),
              ("Uafgjort", "ved 20.000 linjers output: alle tre inden for 3 ms af hinanden.")],
    "fast_link": "Sådan blev det målt, med de rå tal",
    "look_kicker": "Lys og mørk",
    "look_title": "Programmerne bestemmer farven.",
    "look_text": "Lyn følger din Mac mellem lys og mørk eller bliver på den, du vælger. Et program i fuld skærm, der "
                 "maler sin egen baggrund, som vim med et mørkt farveskema, fylder hele sit kort med den, toppen med.",
    "look_points": ["San Francisco til brugerfladen, Menlo eller en hvilken som helst skrift, du vælger, til terminalen",
                    "Seks rolige farver til at markere en fane, og intet andet, der råber",
                    "Et rigtigt Mac-vindue til Indstillinger og en rigtig menulinje med alle kommandoer"],
    "keys_kicker": "Tastatur først",
    "keys_title": "Alt er en genvej væk.",
    "keys": [(["⌘", "T"], "Ny fane"), (["⌘", "D"], "Del til højre"), (["⌘", "⇧", "D"], "Del nedad"),
             (["⌘", "⇧", "↩"], "Zoom en rude"), (["⌘", "P"], "Kommandopalet"), (["⌘", "F"], "Søg i historikken"),
             (["⌘", "G"], "Git-rude"), (["⌘", "⇧", "H"], "Kommandolog")],
    "more_kicker": "Også med",
    "more_title": "Det, en terminal bare skal kunne.",
    "more_points": ["Billeder i teksten og farve-emoji, flag og 👩‍💻 inklusive",
                    "Kitty-tastaturprotokollen, så Shift-Retur når frem til Claude Code",
                    "En kommandolog med hver kommandos resultat, og hvor lang tid den tog",
                    "En notifikation, når en lang kommando bliver færdig i en rude, du ikke kan se",
                    "Søgning, der finder match på tværs af ombrudte linjer og i hele historikken",
                    "Flere vinduer; flyt en fane til et nyt, shells og det hele",
                    "Slip filer på vinduet for at skrive deres stier",
                    "Kommandoer bliver grønne, mens du skriver dem, så snart zsh kan køre dem",
                    "Bracketed paste med en forhåndsvisning, før du indsætter flere linjer"],
    "private_kicker": "Privatliv",
    "private_title": "Ingen konto. Ingen telemetri. Intet netværk.",
    "private_text": "Lyn laver ingen netværkskald af sig selv. Den spørger GitHub om en nyere version, når du vælger Søg "
                    "efter opdateringer, og går ellers kun på nettet, hvis du lader den hente ikoner fra dine projekters "
                    "websteder. Det, du skriver, og det, dine programmer udskriver, bliver mellem dig og dem.",
    "private_facts": ["Ingen konto, ingen statistik, ingen webvisninger",
                      "Kommandologgen ligger i hukommelsen og forsvinder, når ruden lukkes",
                      "Shell-hjælperen svarer kun en Lyn, der er signeret af Lyns udvikler",
                      "Opdateringer tjekkes mod Lyns signatur og Gatekeeper, før de installeres"],
    "private_link": "Læs privatlivspolitikken",
    "price_title": "En terminal, ikke et abonnement.",
    "price_lines": ["Lyn er gratis og har åben kildekode.",
                    "Ingen konto, ingen betalt version, intet holdt tilbage til senere. Koden ligger på GitHub under "
                    "MIT-licensen, og alt i den er det, der kører på din Mac."],
    "selfware_title": "Lavet til én person. Din at skille ad.",
    "selfware_text": "Lyn begyndte som Peters egen terminal, formet efter den måde, han arbejder på, og var hans daglige "
                     "terminal to timer efter den første linje kode. Han kalder det selfware: software lavet til én "
                     "selv. Den har åben kildekode, så du kan bygge din egen ud fra den. Issues og pull requests er "
                     "velkomne, og det er en fork også.",
    "faq_title": "Spørgsmål og svar",
    "faq": [
        ("Hvad koster Lyn?", "Ingenting. Lyn er gratis og har åben kildekode under MIT-licensen, uden konto og uden "
                             "betalt version."),
        ("Hvilke Mac-computere kører den på?", "macOS 12 Monterey eller nyere, på Apple Silicon og Intel. Appen er "
                                               "signeret med Developer ID og notariseret af Apple, så den åbner uden "
                                               "advarsel."),
        ("Hvordan holder jeg den opdateret?", "Vælg Lyn › Søg efter opdateringer…. Lyn henter den nye version, når du siger "
                                              "ok, tjekker signaturen, skifter den ud og genstarter, og dine shells kører "
                                              "videre. Med Homebrew gør brew upgrade --cask lyn det samme."),
        ("Virker min shell-opsætning stadig?", "Ja. Lyn starter din login-shell med din egen konfiguration og ændrer "
                                               "ikke i den. zsh får kommandologgen og farvede kommandoer uden "
                                               "opsætning, fish 4 virker af sig selv, og bash skal have én linje i "
                                               ".bashrc (se Support)."),
        ("Virker den med Claude Code?", "Ja. Claude Code får sit eget ikon i fanen og ruden, Shift-Retur virker gennem "
                                        "Kitty-tastaturprotokollen, og Lyn gør Claudes ønsker om opmærksomhed til "
                                        "notifikationer i macOS."),
        ("Hvad mangler?", "Lyn er version 0.5 og opfører sig som det. Kitty-grafik og Sixel-billeder er der ikke endnu, "
                          "og højre-mod-venstre og andre komplekse skriftsystemer kræver arbejde."),
        ("Hvem laver den?", "Peter Theill, i Danmark, som sin egen daglige terminal. Lyn er en del af Lokal, små apps, "
                            "der holder dine data på din enhed."),
    ],
    "faq_more": f'Noget andet? Se <a href="/support">Support</a>, eller opret et issue på <a href="{REPO}/issues">GitHub</a>.',
    "cta_title": "Stille, hurtig, din.",
    "cta_text": "Gratis · Åben kildekode · Intet forlader din Mac.",
    "footer_tagline": "En stille, hurtig terminal til Mac.",
    "privacy_seo_title": "Lyns privatlivspolitik – ingen konto, ingen telemetri",
    "privacy_seo_description": "Lyn indsamler intet: ingen konto, ingen statistik og ingen netværkskald ud over dem, du selv beder "
                               "om. Det, den gemmer, bliver på din Mac.",
    "privacy_title": "Privatlivspolitik",
    "privacy_lead": "Kort sagt: Lyn indsamler intet om dig. Den har ingen konto, ingen telemetri og ingen server.",
    "privacy_body": [
        ("Det, Lyn sender over netværket", [
            "Intet af sig selv. Når du vælger Lyn › Søg efter opdateringer…, spørger Lyn GitHub om den nyeste "
            "udgivelse og henter den fra GitHub, når du siger ok. Medmindre du slår indstillingen nedenfor til, "
            "er det den eneste forbindelse, Lyn opretter, og GitHubs <a "
            "href=\"https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement\">privatlivserklæring</a>"
            " gælder for den.",
            "Ikoner fra projekters websteder (Indstillinger › Generelt) er slået fra, indtil du slår det til. Når"
            " det er slået til, og du åbner en projektmappe uden ikon, henter Lyn et fra det websted, projektets "
            "filer nævner, og gemmer en kopi på din Mac. Webstedet ser din IP-adresse, som ved ethvert besøg. Når"
            " du kører en udviklingsserver, kan Lyn spørge den om dens ikon; det kald bliver på din Mac.",
            "De programmer, du kører i Lyn, opretter deres egne forbindelser. Lyn ser, logger eller videresender dem "
            "ikke; den tegner kun den tekst, de udskriver.",
        ]),
        ("Det, der bliver på din Mac", [
            "Dine indstillinger, det gemte arbejdsområde (faner, navne, farver, opdelinger og mapper), Lyns filer til "
            "shell-integration og de programikoner, du tilføjer, gemmes i ~/Library/Application Support/Lyn.",
            "Kommandologgen og det output, den opfanger, findes kun i hukommelsen, pr. rude, og forsvinder, når ruden "
            "lukkes, eller Lyn afsluttes.",
            "Shell-hjælperen, lyn-host, holder de sidste 4 MB af hver shells output i hukommelsen, så en genåbnet Lyn "
            "kan vise det igen. En shell, som ingen kobler sig på igen inden for 10 minutter, afsluttes, og dens "
            "output med den.",
            "Din shell kan føre sin egen historik, som den gør i enhver terminal.",
        ]),
        ("Sådan er Lyn beskyttet", [
            "Lyn er signeret med et Apple Developer ID og notariseret af Apple, så din Mac kan tjekke, at det er den "
            "app, vi har lavet, og at ingen har ændret den.",
            "lyn-host betjener kun din egen Lyn: den samme bruger på Mac’en og en proces, som macOS bekræfter er "
            "signeret af Lyns udvikler med Lyns bundle-id. Intet andet program kan starte shells gennem den.",
            "En opdatering installeres kun, hvis den er signeret af Lyns udvikler og godkendt af Gatekeeper.",
            "macOS spørger dig, før programmer i Lyn får adgang til beskyttede mapper, kameraet, mikrofonen eller "
            "andre apps, og du bestemmer.",
            f"Finder du et sikkerhedsproblem, så skriv til {M}.",
        ]),
        ("Downloads", [
            "Lyn hentes fra GitHub, direkte eller gennem Homebrew, under deres egne vilkår. GitHub tæller, hvor ofte "
            "en udgivelsesfil bliver hentet, uden at fortælle os, hvem der hentede den.",
        ]),
        ("Denne hjemmeside", [
            "Denne hjemmeside sætter ingen cookies og har ingen statistik eller sporing. Den leveres af Cloudflare.",
        ]),
        ("Kontakt", [f"Spørgsmål om privatliv kan sendes til {M}."]),
    ],
    "support_seo_title": "Lyn support – hjælp til Mac-terminalen med åben kildekode",
    "support_seo_description": "Hjælp til Lyn på Mac: adgang til mapper, bash-integration, programikoner, "
                               "notifikationer fra Claude Code, skrifter, Option-tasten og hvor Lyn gemmer sine filer.",
    "support_title": "Support",
    "support_lead": f'Lyn har åben kildekode, så spørgsmål og fejl hører bedst hjemme på '
                    f'<a href="{REPO}/issues">GitHub Issues</a>, hvor andre også kan finde svaret. Du kan også skrive '
                    f'til {M}.',
    "contact_issues": "Fejl, spørgsmål og idéer",
    "contact_mail": "Alt, du helst ikke vil skrive offentligt",
    "support_faq": [
        ("macOS spørger, om Lyn må åbne en mappe", [
            "Programmer, du kører i Lyn, beder om beskyttede mapper gennem Lyn, så macOS nævner Lyn. Vælg Tillad for "
            "de mapper, du arbejder i. Du kan ændre det senere under Systemindstillinger › Anonymitet &amp; "
            "sikkerhed › Arkiver &amp; mapper."]),
        ("Kommandologgen i bash", [
            "zsh kræver ingen opsætning, og fish 4 virker af sig selv. Til bash skal du tilføje denne linje i ~/.bashrc:",
            "<code>[[ $TERM_PROGRAM == Lyn ]] &amp;&amp; source \"$HOME/Library/Application Support/Lyn/shell/lyn.bash\"</code>"]),
        ("Giv et program et ikon", [
            "Lyn bruger ikonet fra den app, et program ligger i, eller fra en installeret app med programmets navn. "
            "Til alt andet lægger du en PNG med programmets navn (for eksempel <code>htop.png</code>) i "
            "~/Library/Application Support/Lyn/icons. Den vises, når du har genstartet Lyn."]),
        ("Notifikationer fra Claude Code", [
            "I Claude Code vælger du /config › notifications › iTerm2 (OSC 9). Så sender Lyn en notifikation i macOS, "
            "når Claude har brug for dig i en rude, du ikke kigger på, og et klik på den fører dig derhen."]),
        ("Skift skrift", [
            "Tilføj <code>font_family = \"JetBrains Mono\"</code> (eller en anden installeret skriftfamilie) i "
            "~/Library/Application Support/Lyn/config.toml. Lyn bruger Menlo, når den ikke kan finde skriften. "
            "Tekststørrelsen ændrer du med ⌘+ og ⌘−."]),
        ("Option-tasten som Meta", [
            "Åbn Indstillinger (⌘,), og slå »Brug Option som Alt« til under Tastatur, hvis du bruger Meta-genveje i Emacs eller din "
            "shell."]),
        ("Hvor blev mine shells af?", [
            "Når Lyn er lukket, holder hjælperen på dine shells i 10 minutter. Åbn Lyn inden for den tid, så kommer "
            "hver rude tilbage, som den var; derefter starter ruderne forfra i deres gemte mapper."]),
    ],
    "notfound_title": "Siden findes ikke",
    "notfound_text": "Den side, du leder efter, er flyttet eller har aldrig eksisteret.",
    "notfound_home": "Til forsiden",
}
