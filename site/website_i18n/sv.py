# Swedish website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come
# from build_website.
T = {
    "lang": "sv", "locale": "sv_SE", "prefix": "/sv/",
    "title": "Lyn – en lugn, snabb terminal med öppen källkod för Mac",
    "description": "Lyn är en gratis terminal med öppen källkod för macOS, skriven i Rust: programmens egna ikoner i "
                   "flikar och paneler, skal som överlever omstarter, inget konto.",
    "og_tagline": "En lugn, snabb terminal för Mac.",
    "nav": [("#funktioner", "Funktioner"), ("#integritet", "Integritet"), ("#fragor", "Frågor")],
    "support": "Support", "privacy": "Integritet", "nav_label": "Huvudmeny", "lang_label": "Språk",
    "github": "GitHub",
    "field": {
        "title_lines": ["Blixt utan", "åska."],
        "lead": "Lyn är en terminal för Mac. Den svarar på 27 mikrosekunder, håller dina skal igång när den "
                "avslutas och är alldeles tyst om båda delarna.",
        "download": "Hämta för Mac",
        "brew": "Kopiera Homebrew-kommandot",
        "brew_done": "Kommandot är kopierat",
        "quit": "Avsluta Lyn",
        "open": "Öppna Lyn",
        "closed": "Lyn är avslutat. Alla tre skalen körs fortfarande, och utvecklingsservern svarar som "
                  "vanligt.",
        "closed_one": "Lyn är avslutat. Alla tre skalen körs fortfarande, och utvecklingsservern har besvarat"
                      " 1 förfrågan till.",
        "closed_many": "Lyn är avslutat. Alla tre skalen körs fortfarande, och utvecklingsservern har "
                       "besvarat {n} förfrågningar till.",
        "word": "Kornblixtar lyser över fälten sent i augusti, så långt borta att åskan aldrig hörs. På "
                "danska heter det kornmod, och lyn är ordet för själva blixten. Så är Lyn tänkt: snabbt, och "
                "alldeles tyst.",
        "survive_title": "Avsluta. Öppna igen. Körs fortfarande.",
        "survive": ["En liten hjälpare håller dina skal vid liv när Lyn avslutas, kraschar eller uppdateras. "
                    "Öppna Lyn igen inom tio minuter så är varje panel tillbaka med sin utdata: vim, "
                    "utvecklingsservern och agenten du lämnade mitt i en mening.",
                    "Flikar, namn, färger, delningar och mappar kommer också tillbaka. Spara ett fönster som "
                    "en arbetsytefil och checka in den med ditt projekt."],
        "icons_title": "Se vad som körs var",
        "icons_text": "Varje flik och panel bär ikonen för programmet som körs där. Dela en flik så visar den"
                      " ett kort per panel. Här är {shown} av de {total} inbyggda ikonerna. Vid prompten "
                      "använder Lyn projektets egen.",
        "icons_label": "Skriv ett kommando eller välj en ikon",
        "fast_title": "Svaret är här innan ljudet har rört sig en centimeter",
        "fast_text": "Program frågar terminalen om saker hela dagen: var är markören, vilken färg är det här."
                     " Lyn svarar på 27 mikrosekunder. På den tiden hinner åskan 9 millimeter. Så långt "
                     "kommer den medan varje terminal tänker.",
        "fast_chart": "Så långt hinner ljudet innan varje terminal svarar",
        "fast_bars": [("Lyn, 27 µs", "9 mm"), ("Ghostty, 44 µs", "15 mm"), ("Rex, 47 µs", "16 mm")],
        "fast_notes": ["Från start till ett skal som är redo för dig att skriva i tar det 141 millisekunder.",
                       "Att skriva ut 20 000 rader slutar oavgjort. Alla tre blir klara inom 3 millisekunder "
                       "från varandra.",
                       "Medianvärden, med de tre turvis på samma Mac."],
        "fast_link": "Så mättes det, med de råa siffrorna",
        "look_title": ["Mörkt i skymningen,", "ljust på morgonen"],
        "look_text": "Lyn följer din Mac mellan ljust och mörkt, eller stannar på det du väljer.",
        "look_drag": "Dra över fältet.",
        "look_label": "Jämför mörkt och ljust utseende",
        "look_light": "Lyn med tre flikar i en rundad list och tre paneler: en git-logg, vim med sin egen "
                      "mörka bakgrund och en testkörning",
        "look_dark": "Samma Lyn-fönster i mörkt utseende",
        "sync_title": "Skriv en gång, kör i alla paneler",
        "sync_text": "Tryck på ⌘⇧I så går det du skriver till alla paneler i fliken tills du trycker igen. "
                     "Prova: klicka på en panel och skriv.",
        "synced": "Synk",
        "sync_label": "Kommando för {folder}",
        "more": [("Få en andra åsikt",
                  "⌘⇧E tar svaret i en panel och ger det till agenten i en annan, med frågan om det stämmer."),
                 ("Ta en panel och flytta den",
                  "Dra en panel i rubriken för att byta plats med en annan, docka den på ena sidan eller ge "
                  "den en hel kolumn.")],
        "just_title": "Det en terminal bara ska klara",
        "just": ["Bilder i texten och färgemoji, flaggor och 👩‍💻 inräknade",
                 "Kittys tangentbordsprotokoll, så att Skift-retur når fram till Claude Code",
                 "En kommandologg med varje kommandos resultat och hur lång tid det tog",
                 "En notis när ett långt kommando blir klart i en panel du inte ser",
                 "Sökning som hittar träffar över radbrytningar och i hela historiken",
                 "Kommandon blir gröna medan du skriver dem, så fort zsh kan köra dem",
                 "Bracketed paste, med förhandsvisning innan du klistrar in flera rader",
                 "Tolv språk, och svenska är ett av dem"],
        "keys_title": "Allt från tangentbordet",
        "keys": [("⌘ T", "Ny flik"),
                 ("⌘ D", "Dela till höger"),
                 ("⌘ ⇧ D", "Dela nedåt"),
                 ("⌘ ⇧ ↩", "Zooma en panel"),
                 ("⌘ P", "Kommandopalett"),
                 ("⌘ F", "Sök i historiken"),
                 ("⌘ G", "Git-panel"),
                 ("⌘ ⇧ H", "Kommandologg")],
        "private_title": ["Ingenting lämnar", "din Mac"],
        "private": ["Det finns inget konto, ingen telemetri och ingen webbvy. Lyn går ut på nätet när du "
                    "söker efter uppdateringar, och annars bara om du låter det hämta symboler från dina "
                    "projekts webbplatser.",
                    "Lyn är gratis under MIT-licensen och har ingen betalversion. Peter Theill gjorde det i "
                    "Danmark som sin egen terminal, och källkoden finns där så att du kan göra den till din."],
        "private_link": "Läs integritetspolicyn",
        "end_title": ["Lugn, snabb,", "din"],
        "end_note": "Version {version}, gratis, för macOS 12 eller senare",
    },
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
