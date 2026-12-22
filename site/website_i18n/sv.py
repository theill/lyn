# Swedish website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come
# from build_website.
T = {
    "lang": "sv", "locale": "sv_SE", "prefix": "/sv/",
    "title": "Lyn – en lugn, snabb terminal med öppen källkod för Mac",
    "description": "Lyn är en gratis terminal med öppen källkod för macOS, skriven i Rust: programmens egna ikoner i "
                   "flikar och paneler, skal som överlever omstarter, inget konto.",
    "og_tagline": "En lugn, snabb terminal för Mac.",
    "og_lines": ["En lugn, snabb", "terminal för Mac."],
    "nav": [("#funktioner", "Funktioner"), ("#integritet", "Integritet"), ("#fragor", "Frågor")],
    "support": "Support", "privacy": "Integritet", "nav_label": "Huvudmeny", "lang_label": "Språk",
    "github": "GitHub",
    "eyebrow": "För Mac · Öppen källkod",
    "promise": "En lugn, snabb terminal.",
    "lead": "Lyn håller fönstret lugnt och sätter det som körs i det först. Varje flik och panel visar sitt programs "
            "egen ikon, dina skal fortsätter att köras när Lyn avslutas, och ingenting lämnar din Mac. Lyn är danska "
            "och betyder blixt.",
    "download": "Hämta för Mac", "download_sub": "Gratis · version {version}",
    "source": "Visa källkoden", "source_sub": "MIT-licens, på GitHub",
    "or_brew": "Eller med Homebrew",
    "copy": "Kopiera", "copied": "Kopierat",
    "requirements": "macOS 12 eller senare · Apple Silicon och Intel · signerad och notariserad av Apple",
    "shot_alt": {
        "hero-light": "Lyn med tre flikar i en rundad list och tre paneler: en git-logg, vim med sin egen mörka "
                      "bakgrund och en testkörning",
        "hero-dark": "Samma Lyn-fönster i mörkt utseende",
        "agents": "Claude Code i den ena panelen med Claudes ikon i fliken och panelens rubrik; en bild och "
                  "färgemoji i den andra",
        "quit": "Lyn frågar ”Avsluta Lyn?”: ett kommando körs fortfarande, och Lyn behåller dina skal i tio minuter "
                "efter att det har avslutats",
    },
    "icons_kicker": "Flikar och paneler",
    "icons_title": "Se vad som körs var.",
    "icons_text": "Varje flik heter det som körs i den och har programmets egen ikon. Kör claude så får du Claudes. En "
                  "flik med tre paneler visar tre små kort, ett per panel.",
    "icons_points": ["Ikonerna kommer från programmets app, eller från en PNG som du lägger i Lyns mapp för ikoner",
                     "Varje panel är ett rundat kort med en rubrik där du delar, zoomar och stänger den",
                     "Paneler utan fokus är tonade, så att den du skriver i syns tydligt",
                     "Delningarna förblir jämna tills du själv drar i en avdelare, upp till 32 paneler per flik"],
    "survive_kicker": "Skalen överlever",
    "survive_title": "Avsluta. Öppna igen. Körs fortfarande.",
    "survive_text": "En liten hjälpare håller dina skal igång när Lyn avslutas, kraschar eller uppdateras. Öppna Lyn "
                    "igen så är varje panel tillbaka med sin utdata: vim, din utvecklingsserver och agenten du lämnade "
                    "mitt i en mening är där de var.",
    "survive_points": ["Flikar, namn, färger, delningar och mappar kommer tillbaka av sig själva",
                       "De senaste 4 MB av varje skals utdata visas igen",
                       "En uppdatering startar om Lyn utan att avsluta ett enda skal",
                       "Spara ett fönster som en arbetsytefil och checka in den med ditt projekt"],
    "fast_kicker": "Snabb, och uppmätt",
    "fast_title": "Skriven i Rust, ritad med Metal.",
    "fast_text": "Lyn läser ditt skal i en egen tråd, ritar bara det som har ändrats och svarar på ett programs frågor "
                 "från tråden som läste dem. Med Lyn, Ghostty och Rex turvis på samma Mac är det här medianvärdena.",
    "stats": [("27 µs", "för att svara på ett programs fråga till terminalen. Ghostty tog 44 µs, Rex 47 µs."),
              ("141 ms", "från start till ett skal som är redo för dig att skriva i."),
              ("Oavgjort", "vid utskrift av 20 000 rader: alla tre inom 3 ms från varandra.")],
    "fast_link": "Så mättes det, med de råa siffrorna",
    "look_kicker": "Ljust och mörkt",
    "look_title": "Programmen bestämmer färgen.",
    "look_text": "Lyn följer din Mac mellan ljust och mörkt, eller stannar på det du väljer. Ett program i helskärm som "
                 "målar sin egen bakgrund, som vim med ett mörkt färgschema, fyller hela sitt kort med den, rubriken "
                 "också.",
    "look_points": ["San Francisco för gränssnittet, Menlo eller valfritt typsnitt för terminalen",
                    "Sex lugna färger för att märka en flik, och inget annat som skriker",
                    "Ett riktigt Mac-fönster för Inställningar och en riktig menyrad med alla kommandon"],
    "keys_kicker": "Tangentbordet först",
    "keys_title": "Allt finns ett kortkommando bort.",
    "keys": [(["⌘", "T"], "Ny flik"), (["⌘", "D"], "Dela till höger"), (["⌘", "⇧", "D"], "Dela nedåt"),
             (["⌘", "⇧", "↩"], "Zooma en panel"), (["⌘", "P"], "Kommandopalett"), (["⌘", "F"], "Sök i historiken"),
             (["⌘", "G"], "Git-panel"), (["⌘", "⇧", "H"], "Kommandologg")],
    "more_kicker": "Dessutom",
    "more_title": "Det en terminal bara ska klara.",
    "more_points": ["Bilder i texten och färgemoji, flaggor och 👩‍💻 inräknade",
                    "Kittys tangentbordsprotokoll, så att Skift-retur når fram till Claude Code",
                    "En kommandologg med varje kommandos resultat och hur lång tid det tog",
                    "En notis när ett långt kommando blir klart i en panel du inte ser",
                    "Sökning som hittar träffar över radbrytningar och i hela historiken",
                    "Flera fönster; flytta en flik till ett nytt, med skal och allt",
                    "Släpp filer på fönstret för att skriva in deras sökvägar",
                    "Kommandon blir gröna medan du skriver dem, så fort zsh kan köra dem",
                    "Bracketed paste, med förhandsvisning innan du klistrar in flera rader"],
    "private_kicker": "Integritet",
    "private_title": "Inget konto. Ingen telemetri. Inget nätverk.",
    "private_text": "Lyn gör inga egna nätverksanrop. Den frågar GitHub efter en nyare version när du väljer Sök efter "
                    "uppdateringar, och går annars bara ut på nätet om du låter den hämta symboler från dina projekts "
                    "webbplatser. Det du skriver och det dina program skriver ut stannar mellan dig och dem.",
    "private_facts": ["Inget konto, ingen statistik, inga webbvyer",
                      "Kommandologgen finns i minnet och försvinner när panelen stängs",
                      "Skalhjälparen svarar bara en Lyn som är signerad av Lyns utvecklare",
                      "Uppdateringar kontrolleras mot Lyns signatur och Gatekeeper innan de installeras"],
    "private_link": "Läs integritetspolicyn",
    "price_title": "En terminal, inte en prenumeration.",
    "price_lines": ["Lyn är gratis och har öppen källkod.",
                    "Inget konto, ingen betalnivå, inget som hålls tillbaka till senare. Koden finns på GitHub under "
                    "MIT-licensen, och allt i den är det som körs på din Mac."],
    "selfware_title": "Gjord för en person. Din att ta isär.",
    "selfware_text": "Lyn började som Peters egen terminal, formad efter hur han arbetar, och var hans vardagsterminal "
                     "två timmar efter första raden kod. Han kallar det selfware: mjukvara gjord för en själv. Den har "
                     "öppen källkod så att du kan bygga din egen utifrån den. Issues och pull requests är välkomna, och "
                     "en fork är också välkommen.",
    "faq_title": "Frågor och svar",
    "faq": [
        ("Vad kostar Lyn?", "Ingenting. Lyn är gratis och har öppen källkod under MIT-licensen, utan konto och utan "
                            "betalversion."),
        ("Vilka Mac-datorer fungerar den på?", "macOS 12 Monterey eller senare, på Apple Silicon och Intel. Appen är "
                                               "signerad med Developer ID och notariserad av Apple, så den öppnas utan "
                                               "varning."),
        ("Hur håller jag den uppdaterad?", "Välj Lyn › Sök efter uppdateringar…. Lyn hämtar den nya versionen när du säger "
                                           "ok, kontrollerar signaturen, byter ut den och startar om, och dina skal "
                                           "fortsätter att köras. Med Homebrew gör brew upgrade --cask lyn samma sak."),
        ("Fungerar mina skalinställningar fortfarande?", "Ja. Lyn startar ditt inloggningsskal med din egen "
                                                         "konfiguration och ändrar inte i den. zsh får kommandologgen "
                                                         "och färgade kommandon utan inställningar, fish 4 fungerar av "
                                                         "sig självt, och bash behöver en rad i .bashrc (se Support)."),
        ("Fungerar den med Claude Code?", "Ja. Claude Code får en egen ikon i fliken och panelen, Skift-retur fungerar "
                                          "via Kittys tangentbordsprotokoll, och Lyn gör om Claudes begäran om "
                                          "uppmärksamhet till notiser i macOS."),
        ("Vad saknas?", "Lyn är version 0.5 och beter sig som en sådan. Kitty-grafik och Sixel-bilder finns inte än, och "
                        "höger-till-vänster och andra komplexa skriftsystem behöver arbete."),
        ("Vem gör den?", "Peter Theill, i Danmark, som sin egen vardagsterminal. Lyn är en del av Lokal, små appar som "
                         "håller dina data på din enhet."),
    ],
    "faq_more": f'Något annat? Se <a href="/support">Support</a> eller öppna ett issue på <a href="{REPO}/issues">GitHub</a>.',
    "cta_title": "Lugn, snabb, din.",
    "cta_text": "Gratis · Öppen källkod · Ingenting lämnar din Mac.",
    "footer_tagline": "En lugn, snabb terminal för Mac.",
    "privacy_seo_title": "Lyns integritetspolicy – inget konto, ingen telemetri",
    "privacy_seo_description": "Lyn samlar inte in något: inget konto, ingen statistik och inga nätverksanrop utöver dem du själv "
                               "ber om. Det den sparar stannar på din Mac.",
    "privacy_title": "Integritetspolicy",
    "privacy_lead": "Kort sagt: Lyn samlar inte in något om dig. Den har inget konto, ingen telemetri och ingen egen "
                    "server.",
    "privacy_body": [
        ("Vad Lyn skickar över nätverket", [
            "Ingenting på egen hand. När du väljer Lyn › Sök efter uppdateringar… frågar Lyn GitHub efter den "
            "senaste versionen och hämtar den från GitHub när du säger ok. Om du inte slår på valet nedan är det "
            "den enda anslutning Lyn gör, och GitHubs <a "
            "href=\"https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement\">integritetspolicy</a>"
            " gäller för den.",
            "Symboler från projekts webbplatser (Inställningar › Allmänt) är av tills du slår på det. När det är "
            "på och du öppnar en projektmapp utan symbol hämtar Lyn en från webbplatsen som anges i projektets "
            "filer och sparar en kopia på din Mac. Webbplatsen ser din IP-adress, som vid alla besök. När du kör "
            "en utvecklingsserver kan Lyn fråga den efter dess symbol; den förfrågan stannar på din Mac.",
            "Programmen du kör i Lyn gör sina egna anslutningar. Lyn ser, loggar eller vidarebefordrar dem inte; den "
            "ritar bara texten de skriver ut.",
        ]),
        ("Det som stannar på din Mac", [
            "Dina inställningar, den sparade arbetsytan (flikar, namn, färger, delningar och mappar), Lyns filer för "
            "skalintegration och de programikoner du lägger till sparas i ~/Library/Application Support/Lyn.",
            "Kommandologgen och utdatan den fångar finns bara i minnet, per panel, och försvinner när panelen stängs "
            "eller Lyn avslutas.",
            "Skalhjälparen, lyn-host, håller de senaste 4 MB av varje skals utdata i minnet så att en Lyn som öppnas "
            "igen kan visa den. Ett skal som ingen ansluter till igen inom 10 minuter avslutas, och dess utdata med "
            "det.",
            "Ditt skal kan spara sin egen historik, som det gör i alla terminaler.",
        ]),
        ("Så skyddas Lyn", [
            "Lyn är signerad med ett Apple Developer ID och notariserad av Apple, så din Mac kan kontrollera att det "
            "är appen vi har gjort och att ingen har ändrat den.",
            "lyn-host betjänar bara din egen Lyn: samma användare på datorn, och en process som macOS bekräftar är "
            "signerad av Lyns utvecklare med Lyns bundle-id. Inget annat program kan starta skal genom den.",
            "En uppdatering installeras bara om den är signerad av Lyns utvecklare och godkänd av Gatekeeper.",
            "macOS frågar dig innan program i Lyn kommer åt skyddade mappar, kameran, mikrofonen eller andra appar, "
            "och du bestämmer.",
            f"Om du hittar ett säkerhetsproblem, skriv till {M}.",
        ]),
        ("Nedladdningar", [
            "Lyn hämtas från GitHub, direkt eller via Homebrew, under deras egna villkor. GitHub räknar hur ofta en "
            "versionsfil hämtas, utan att berätta för oss vem som hämtade den.",
        ]),
        ("Den här webbplatsen", [
            "Den här webbplatsen sätter inga cookies och har ingen statistik eller spårning. Den levereras av "
            "Cloudflare.",
        ]),
        ("Kontakt", [f"Frågor om integritet skickas till {M}."]),
    ],
    "support_seo_title": "Lyn support – hjälp med Mac-terminalen med öppen källkod",
    "support_seo_description": "Hjälp med Lyn för Mac: åtkomst till mappar, bash-integration, programikoner, notiser "
                               "från Claude Code, typsnitt, Option-tangenten och var Lyn sparar sina filer.",
    "support_title": "Support",
    "support_lead": f'Lyn har öppen källkod, så frågor och buggar tas helst upp på '
                    f'<a href="{REPO}/issues">GitHub Issues</a>, där andra också kan hitta svaret. Du kan också '
                    f'mejla {M}.',
    "contact_issues": "Buggar, frågor och idéer",
    "contact_mail": "Sådant du helst inte skriver offentligt",
    "support_faq": [
        ("macOS frågar om Lyn får öppna en mapp", [
            "Program som du kör i Lyn ber om skyddade mappar via Lyn, så macOS nämner Lyn. Välj Tillåt för mapparna "
            "du arbetar i. Du kan ändra det senare under Systeminställningar › Integritet och säkerhet › Filer och "
            "mappar."]),
        ("Kommandologgen i bash", [
            "zsh behöver inga inställningar och fish 4 fungerar av sig självt. För bash lägger du till den här raden i "
            "~/.bashrc:",
            "<code>[[ $TERM_PROGRAM == Lyn ]] &amp;&amp; source \"$HOME/Library/Application Support/Lyn/shell/lyn.bash\"</code>"]),
        ("Ge ett program en ikon", [
            "Lyn tar ikonen från appen som ett program ligger i, eller från en installerad app med programmets namn. "
            "För allt annat lägger du en PNG med programmets namn (till exempel <code>htop.png</code>) i "
            "~/Library/Application Support/Lyn/icons. Den visas när du har startat om Lyn."]),
        ("Notiser från Claude Code", [
            "I Claude Code väljer du /config › notifications › iTerm2 (OSC 9). Då visar Lyn en notis i macOS när "
            "Claude behöver dig i en panel du inte tittar på, och ett klick på den tar dig dit."]),
        ("Byta typsnitt", [
            "Lägg till <code>font_family = \"JetBrains Mono\"</code> (eller någon annan installerad typsnittsfamilj) i "
            "~/Library/Application Support/Lyn/config.toml. Lyn använder Menlo när typsnittet inte hittas. "
            "Textstorleken ändrar du med ⌘+ och ⌘−."]),
        ("Option-tangenten som Meta", [
            "Öppna Inställningar (⌘,) och slå på ”Använd Option som Alt” under Tangentbord om du använder Meta-kortkommandon i Emacs "
            "eller ditt skal."]),
        ("Vart tog mina skal vägen?", [
            "När Lyn har avslutats behåller hjälparen dina skal i 10 minuter. Öppna Lyn inom den tiden så kommer varje "
            "panel tillbaka som den var; efter det startar panelerna från början i sina sparade mappar."]),
    ],
    "notfound_title": "Sidan hittades inte",
    "notfound_text": "Sidan du letar efter har flyttats eller har aldrig funnits.",
    "notfound_home": "Till startsidan",
}
