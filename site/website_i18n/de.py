# German website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come from build_website.
T = {
    "lang": "de", "locale": "de_DE", "prefix": "/de/",
    "title": "Lyn – ruhiges, schnelles Open-Source-Terminal für den Mac",
    "description": "Lyn ist ein kostenloses Open-Source-Terminal für macOS in Rust: echte Programm-Icons in Tabs und "
                   "Bereichen, Shells, die Neustarts überstehen, keine Telemetrie.",
    "og_tagline": "Ein ruhiges, schnelles Terminal für den Mac.",
    "og_lines": ["Ein ruhiges, schnelles", "Terminal für den Mac."],
    "nav": [("#funktionen", "Funktionen"), ("#datenschutz", "Datenschutz"), ("#faq", "FAQ")],
    "support": "Support", "privacy": "Datenschutz", "nav_label": "Hauptmenü", "lang_label": "Sprache",
    "github": "GitHub",
    "eyebrow": "Für den Mac · Open Source",
    "promise": "Ein ruhiges, schnelles Terminal.",
    "lead": "Lyn hält das Fenster ruhig und stellt nach vorn, was darin läuft. Jeder Tab und jeder Bereich zeigt das "
            "echte Icon seines Programms, deine Shells laufen weiter, wenn Lyn sich beendet, und nichts verlässt "
            "deinen Mac. Lyn ist Dänisch für Blitz.",
    "download": "Für den Mac laden", "download_sub": "Kostenlos · Version {version}",
    "source": "Quellcode ansehen", "source_sub": "MIT-Lizenz, auf GitHub",
    "or_brew": "Oder mit Homebrew",
    "copy": "Kopieren", "copied": "Kopiert",
    "requirements": "macOS 12 oder neuer · Apple Silicon und Intel · von Apple signiert und notarisiert",
    "shot_alt": {
        "hero-light": "Lyn mit drei Tabs in einer abgerundeten Leiste und drei Bereichen: ein git log, vim mit "
                      "eigenem dunklem Hintergrund und ein Testlauf",
        "hero-dark": "Dasselbe Lyn-Fenster im dunklen Erscheinungsbild",
        "agents": "Claude Code in einem Bereich, mit Claudes Icon im Tab und in der Kopfzeile des Bereichs; im "
                  "anderen ein eingebettetes Bild und farbige Emoji",
        "quit": "Lyn fragt „Lyn beenden?“: Ein Befehl läuft noch, und Lyn behält deine Shells nach dem Beenden zehn "
                "Minuten lang",
    },
    "icons_kicker": "Tabs und Bereiche",
    "icons_title": "Sieh, was wo läuft.",
    "icons_text": "Jeder Tab heißt nach dem, was darin läuft, und trägt das Icon dieses Programms. Startest du claude, "
                  "bekommst du das von Claude; ein Tab mit drei Bereichen fächert drei kleine Karten auf, eine pro "
                  "Bereich.",
    "icons_points": ["Icons kommen aus der App des Programms oder aus einem PNG, das du in Lyns Icon-Ordner legst",
                     "Jeder Bereich ist eine abgerundete Karte mit einer Kopfzeile zum Teilen, Zoomen und Schließen",
                     "Bereiche ohne Fokus sind blasser, damit der hervorsticht, in den du tippst",
                     "Teilungen bleiben gleichmäßig, bis du selbst einen Trenner ziehst, bis zu 32 Bereiche pro Tab"],
    "survive_kicker": "Shells bleiben",
    "survive_title": "Beenden. Wieder öffnen. Läuft noch.",
    "survive_text": "Ein kleiner Helfer hält deine Shells am Laufen, wenn Lyn beendet wird, abstürzt oder sich "
                    "aktualisiert. Öffne Lyn wieder, und jeder Bereich ist mit seiner Ausgabe zurück: vim, dein "
                    "Dev-Server und der Agent, den du mitten im Satz verlassen hast, sind da, wo sie waren.",
    "survive_points": ["Tabs, Namen, Farben, Teilungen und Ordner kommen von selbst zurück",
                       "Die letzten 4 MB Ausgabe jeder Shell werden wieder angezeigt",
                       "Ein Update startet Lyn neu, ohne eine einzige Shell zu beenden",
                       "Speichere ein Fenster als Workspace-Datei und committe sie mit deinem Projekt"],
    "fast_kicker": "Schnell, und gemessen",
    "fast_title": "In Rust geschrieben, mit Metal gezeichnet.",
    "fast_text": "Lyn liest deine Shell in einem eigenen Thread, zeichnet nur, was sich geändert hat, und beantwortet "
                 "die Fragen eines Programms in dem Thread, der sie gelesen hat. Lyn, Ghostty und Rex liefen "
                 "abwechselnd auf demselben Mac; das sind die Mediane.",
    "stats": [("27 µs", "bis die Frage eines Programms an das Terminal beantwortet ist. Ghostty brauchte 44 µs, Rex "
                        "47 µs."),
              ("141 ms", "vom Start bis zu einer Shell, in die du tippen kannst."),
              ("Remis", "beim Ausgeben von 20.000 Zeilen: alle drei innerhalb von 3 ms.")],
    "fast_link": "Wie gemessen wurde, mit den Rohdaten",
    "look_kicker": "Hell und dunkel",
    "look_title": "Die Programme bestimmen die Farbe.",
    "look_text": "Lyn folgt deinem Mac zwischen hell und dunkel oder bleibt bei dem, was du wählst. Ein Programm, das "
                 "den ganzen Bereich nutzt und seinen eigenen Hintergrund malt, etwa vim mit einem dunklen "
                 "Farbschema, füllt damit seine ganze Karte, samt Kopfzeile.",
    "look_points": ["San Francisco für die Oberfläche, Menlo oder eine Schrift deiner Wahl fürs Terminal",
                    "Sechs ruhige Farben, um einen Tab zu markieren, und sonst nichts, was schreit",
                    "Native Einstellungen und eine native Menüleiste mit jedem Befehl darin"],
    "keys_kicker": "Tastatur zuerst",
    "keys_title": "Alles ist nur einen Kurzbefehl entfernt.",
    "keys": [(["⌘", "T"], "Neuer Tab"), (["⌘", "D"], "Rechts teilen"), (["⌘", "⇧", "D"], "Unten teilen"),
             (["⌘", "⇧", "↩"], "Bereich zoomen"), (["⌘", "P"], "Befehlspalette"), (["⌘", "F"], "Verlauf durchsuchen"),
             (["⌘", "G"], "Git-Bereich"), (["⌘", "⇧", "H"], "Befehlsjournal")],
    "more_kicker": "Außerdem dabei",
    "more_title": "Was ein Terminal einfach können sollte.",
    "more_points": ["Eingebettete Bilder und farbige Emoji, Flaggen und 👩‍💻 inklusive",
                    "Das Kitty-Tastaturprotokoll, damit Shift-Return bei Claude Code ankommt",
                    "Ein Befehlsjournal mit dem Ergebnis jedes Befehls und seiner Dauer",
                    "Eine Mitteilung, wenn ein langer Befehl in einem Bereich fertig wird, den du nicht siehst",
                    "Eine Suche, die Treffer über umbrochene Zeilen hinweg und im ganzen Verlauf findet",
                    "Mehrere Fenster; schieb einen Tab samt Shells in ein neues",
                    "Zieh Dateien aufs Fenster, um ihre Pfade einzutippen",
                    "Befehle werden beim Tippen grün, sobald zsh sie ausführen kann",
                    "Bracketed Paste, mit einer Vorschau, bevor du mehrere Zeilen einfügst"],
    "private_kicker": "Datenschutz",
    "private_title": "Kein Konto. Keine Telemetrie. Kein Netzwerk.",
    "private_text": "Lyn stellt von sich aus keine Netzwerkanfragen. Es fragt GitHub nach einer neueren Version, wenn du "
                    "„Nach Updates suchen“ wählst, und geht sonst nur online, wenn du es Symbole von den Websites deiner "
                    "Projekte laden lässt. Was du tippst und was deine Programme ausgeben, bleibt zwischen dir und ihnen.",
    "private_facts": ["Kein Konto, keine Analyse, keine Web-Views",
                      "Das Befehlsjournal liegt im Arbeitsspeicher und verschwindet, wenn der Bereich schließt",
                      "Der Shell-Helfer antwortet nur einem Lyn, das von Lyns Entwickler signiert ist",
                      "Updates werden vor der Installation gegen Lyns Signatur und Gatekeeper geprüft"],
    "private_link": "Datenschutzerklärung lesen",
    "price_title": "Ein Terminal, kein Abo.",
    "price_lines": ["Lyn ist kostenlos und Open Source.",
                    "Kein Konto, keine Bezahlstufe, nichts für später zurückgehalten. Der Code steht unter "
                    "MIT-Lizenz auf GitHub, und alles darin ist das, was auf deinem Mac läuft."],
    "selfware_title": "Für einen Menschen gemacht. Für dich zum Auseinandernehmen.",
    "selfware_text": "Lyn begann als Peters eigenes Terminal, zugeschnitten darauf, wie er arbeitet, und war zwei "
                     "Stunden nach der ersten Zeile sein Terminal für jeden Tag. Er nennt das Selfware: Software für "
                     "sich selbst. Lyn ist Open Source, damit du daraus dein eigenes bauen kannst: Issues und Pull "
                     "Requests sind willkommen, ein Fork ebenso.",
    "faq_title": "Fragen und Antworten",
    "faq": [
        ("Was kostet Lyn?", "Nichts. Lyn ist kostenlos und Open Source unter der MIT-Lizenz, ohne Konto und ohne "
                            "Bezahlversion."),
        ("Auf welchen Macs läuft es?", "macOS 12 Monterey oder neuer, auf Apple Silicon und Intel. Die App ist mit "
                                       "einer Developer ID signiert und von Apple notarisiert, sie öffnet sich also "
                                       "ohne Warnung."),
        ("Wie halte ich es aktuell?", "Wähle Lyn › Nach Updates suchen …. Lyn lädt die neue Version nach deinem OK, "
                                      "prüft ihre Signatur, tauscht sie aus und startet neu, und deine Shells laufen "
                                      "weiter. Mit Homebrew macht brew upgrade --cask lyn dasselbe."),
        ("Funktioniert mein Shell-Setup weiter?", "Ja. Lyn startet deine Login-Shell mit deiner eigenen Konfiguration "
                                                  "und ändert sie nicht. zsh bekommt das Befehlsjournal und die "
                                                  "Befehlsfärbung ohne Einrichtung, fish 4 funktioniert von selbst, "
                                                  "und bash braucht eine Zeile in .bashrc (siehe Support)."),
        ("Funktioniert es mit Claude Code?", "Ja. Claude Code bekommt sein eigenes Icon im Tab und im Bereich, "
                                             "Shift-Return funktioniert über das Kitty-Tastaturprotokoll, und Lyn "
                                             "macht aus Claudes Bitten um Aufmerksamkeit macOS-Mitteilungen."),
        ("Was fehlt noch?", "Lyn ist Version 0.5 und verhält sich auch so. Kitty-Grafiken und Sixel-Bilder gibt es "
                            "noch nicht, und Rechts-nach-links- und andere komplexe Schriften brauchen noch Arbeit."),
        ("Wer macht es?", "Peter Theill in Dänemark, als sein eigenes Terminal für jeden Tag. Lyn gehört zu Lokal, "
                          "kleinen Apps, die deine Daten auf deinem Gerät lassen."),
    ],
    "faq_more": f'Noch etwas? Sieh unter <a href="/support">Support</a> nach oder eröffne ein Issue auf '
                f'<a href="{REPO}/issues">GitHub</a>.',
    "cta_title": "Ruhig, schnell, deins.",
    "cta_text": "Kostenlos · Open Source · Nichts verlässt deinen Mac.",
    "footer_tagline": "Ein ruhiges, schnelles Terminal für den Mac.",
    "privacy_seo_title": "Datenschutz bei Lyn – ohne Konto, Telemetrie und Netzwerk",
    "privacy_seo_description": "Lyn sammelt nichts: kein Konto, keine Analyse, keine Netzwerkanfragen außer denen, die du selbst "
                               "auslöst. Was es speichert, bleibt auf deinem Mac.",
    "privacy_title": "Datenschutzerklärung",
    "privacy_lead": "Kurz gesagt: Lyn sammelt nichts über dich. Es hat kein Konto, keine Telemetrie und keinen "
                    "eigenen Server.",
    "privacy_body": [
        ("Was Lyn über das Netzwerk sendet", [
            "Von sich aus nichts. Wenn du Lyn › Nach Updates suchen … wählst, fragt Lyn GitHub nach der neuesten "
            "Version und lädt sie nach deinem OK von GitHub. Solange du die Option unten nicht einschaltest, ist "
            "das die einzige Verbindung, die Lyn herstellt, und dafür gilt die <a "
            "href=\"https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement\">Datenschutzerklärung</a>"
            " von GitHub.",
            "„Symbole von Projekt-Websites“ (Einstellungen › Allgemein) ist aus, bis du es einschaltest. Ist es "
            "an und du öffnest einen Projektordner ohne Symbol, lädt Lyn eines von der Website, die in den "
            "Projektdateien steht, und behält eine Kopie auf deinem Mac. Diese Website sieht deine IP-Adresse, "
            "wie bei jedem Besuch. Wenn du einen Entwicklungsserver startest, fragt Lyn ihn eventuell nach seinem"
            " Symbol; diese Anfrage bleibt auf deinem Mac.",
            "Die Programme, die du in Lyn ausführst, bauen ihre eigenen Verbindungen auf. Lyn sieht sie nicht, "
            "protokolliert sie nicht und leitet sie nicht weiter; es zeichnet nur den Text, den sie ausgeben.",
        ]),
        ("Was auf deinem Mac bleibt", [
            "Deine Einstellungen, der gespeicherte Workspace (Tabs, Namen, Farben, Teilungen und Ordner), Lyns Dateien "
            "für die Shell-Integration und alle Programm-Icons, die du hinzufügst, liegen in "
            "~/Library/Application Support/Lyn.",
            "Das Befehlsjournal und die Ausgabe, die es festhält, liegen nur im Arbeitsspeicher, pro Bereich, und sind "
            "weg, wenn der Bereich schließt oder Lyn beendet wird.",
            "Der Shell-Helfer lyn-host behält die letzten 4 MB Ausgabe jeder Shell im Arbeitsspeicher, damit ein "
            "wieder geöffnetes Lyn sie erneut zeigen kann. Eine Shell, mit der sich innerhalb von 10 Minuten niemand "
            "wieder verbindet, wird beendet, und ihre Ausgabe mit ihr.",
            "Deine Shell führt vielleicht ihren eigenen Verlauf, wie in jedem Terminal.",
        ]),
        ("Wie Lyn geschützt ist", [
            "Lyn ist mit einer Apple Developer ID signiert und von Apple notarisiert, damit dein Mac prüfen kann, dass "
            "es die App ist, die wir gemacht haben, und dass niemand sie verändert hat.",
            "lyn-host bedient nur dein eigenes Lyn: denselben Benutzer auf dem Mac und einen Prozess, von dem macOS "
            "bestätigt, dass er von Lyns Entwickler mit Lyns Bundle-ID signiert ist. Kein anderes Programm kann "
            "darüber Shells starten.",
            "Ein Update wird nur installiert, wenn es von Lyns Entwickler signiert ist und Gatekeeper es akzeptiert.",
            "macOS fragt dich, bevor Programme in Lyn auf geschützte Ordner, die Kamera, das Mikrofon oder andere Apps "
            "zugreifen, und du entscheidest.",
            f"Wenn du ein Sicherheitsproblem findest, schreib an {M}.",
        ]),
        ("Downloads", [
            "Lyn wird von GitHub geladen, direkt oder über Homebrew, zu deren eigenen Bedingungen. GitHub zählt, wie "
            "oft eine Release-Datei geladen wird, ohne uns zu sagen, wer sie geladen hat.",
        ]),
        ("Diese Website", [
            "Diese Website setzt keine Cookies und hat keine Analyse und kein Tracking. Sie wird von Cloudflare "
            "ausgeliefert.",
        ]),
        ("Kontakt", [f"Fragen zum Datenschutz gehen an {M}."]),
    ],
    "support_seo_title": "Lyn Support – Hilfe zum Open-Source-Terminal für den Mac",
    "support_seo_description": "Hilfe zu Lyn für den Mac: Ordnerzugriff, bash-Integration, Programm-Icons, "
                               "Mitteilungen von Claude Code, Schriften, Wahltaste und wo Lyn seine Dateien ablegt.",
    "support_title": "Support",
    "support_lead": f'Lyn ist Open Source, deshalb stellst du Fragen und meldest Fehler am besten als Issue auf '
                    f'<a href="{REPO}/issues">GitHub</a>, wo auch andere die Antwort finden. Du kannst auch an {M} '
                    f'schreiben.',
    "contact_issues": "Fehler, Fragen und Ideen",
    "contact_mail": "Alles, was du lieber nicht öffentlich postest",
    "support_faq": [
        ("macOS fragt, ob Lyn einen Ordner öffnen darf", [
            "Programme, die du in Lyn ausführst, fragen über Lyn nach geschützten Ordnern, deshalb nennt macOS Lyn. "
            "Wähle „Erlauben“ für die Ordner, in denen du arbeitest. Du kannst das später unter Systemeinstellungen › "
            "Datenschutz & Sicherheit › Dateien und Ordner ändern."]),
        ("Das Befehlsjournal in bash", [
            "zsh braucht keine Einrichtung, und fish 4 funktioniert von selbst. Für bash fügst du diese Zeile in "
            "~/.bashrc ein:",
            "<code>[[ $TERM_PROGRAM == Lyn ]] &amp;&amp; source \"$HOME/Library/Application Support/Lyn/shell/lyn.bash\"</code>"]),
        ("Einem Programm ein Icon geben", [
            "Lyn nimmt das Icon der App, in der ein Programm steckt, oder einer installierten App mit dem Namen des "
            "Programms. Für alles andere legst du ein PNG mit dem Namen des Programms (zum Beispiel "
            "<code>htop.png</code>) in ~/Library/Application Support/Lyn/icons. Es erscheint nach einem Neustart von "
            "Lyn."]),
        ("Mitteilungen von Claude Code", [
            "Wähle in Claude Code /config › notifications › iTerm2 (OSC 9). Lyn zeigt dann eine macOS-Mitteilung, "
            "wenn Claude dich in einem Bereich braucht, den du gerade nicht ansiehst, und ein Klick darauf bringt dich "
            "dorthin."]),
        ("Die Schrift ändern", [
            "Füg <code>font_family = \"JetBrains Mono\"</code> (oder eine andere installierte Schriftfamilie) in "
            "~/Library/Application Support/Lyn/config.toml ein. Findet Lyn die Schrift nicht, nimmt es Menlo. Die "
            "Textgröße änderst du mit ⌘+ und ⌘−."]),
        ("Die Wahltaste als Meta", [
            "Öffne die Einstellungen (⌘,) und schalte unter „Tastatur“ die Option „Wahltaste als Alt verwenden“ ein, "
            "wenn du Meta-Kurzbefehle in Emacs oder deiner Shell nutzt."]),
        ("Wo sind meine Shells?", [
            "Nachdem Lyn beendet wurde, behält sein Helfer deine Shells 10 Minuten lang. Öffnest du Lyn in dieser "
            "Zeit, kommt jeder Bereich zurück, wie er war; danach starten die Bereiche frisch in ihren gespeicherten "
            "Ordnern."]),
    ],
    "notfound_title": "Seite nicht gefunden",
    "notfound_text": "Die Seite, die du suchst, ist umgezogen oder hat nie existiert.",
    "notfound_home": "Zur Startseite",
}
