# Italian website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come from build_website.
T = {
    "lang": "it", "locale": "it_IT", "prefix": "/it/",
    "title": "Lyn – un terminale tranquillo, veloce e open source per Mac",
    "description": "Lyn è un terminale gratis e open source per macOS in Rust: icone vere in schede e "
                   "pannelli, shell che sopravvivono ai riavvii, niente account né telemetria.",
    "og_tagline": "Un terminale tranquillo e veloce per Mac.",
    "nav": [("#funzioni", "Funzioni"), ("#privacy", "Privacy"), ("#domande", "Domande")],
    "support": "Supporto", "privacy": "Privacy", "nav_label": "Menu principale", "lang_label": "Lingua",
    "github": "GitHub",
    "field": {
        "title_lines": ["Lampo senza", "tuono."],
        "lead": "Lyn è un terminale per Mac. Risponde in 27 microsecondi, tiene in vita le tue shell quando "
                "si chiude e non fa rumore né per l’una né per l’altra cosa.",
        "download": "Scarica per Mac",
        "brew": "Copia il comando Homebrew",
        "brew_done": "Comando copiato",
        "quit": "Esci da Lyn",
        "open": "Apri Lyn",
        "closed": "Lyn è chiuso. Tutte e tre le shell girano ancora e il server di sviluppo continua a "
                  "rispondere.",
        "closed_one": "Lyn è chiuso. Tutte e tre le shell girano ancora e il server di sviluppo ha risposto a"
                      " 1 altra richiesta.",
        "closed_many": "Lyn è chiuso. Tutte e tre le shell girano ancora e il server di sviluppo ha risposto "
                       "ad altre {n} richieste.",
        "word": "I danesi hanno una parola per questo cielo. Kornmod sono i lampi d’estate troppo lontani per"
                " sentirne il tuono, sopra l’orzo, alla fine di agosto. Lyn è la parola per il lampo stesso.",
        "survive_title": "Chiudi. Riapri. Ancora in esecuzione.",
        "survive": ["Un piccolo processo di supporto tiene in vita le tue shell quando Lyn si chiude, va in "
                    "crash o si aggiorna. Riapri Lyn entro dieci minuti e ogni pannello torna con il suo "
                    "output: vim, il server di sviluppo, l’agente lasciato a metà frase.",
                    "Tornano anche schede, nomi, colori, divisioni e cartelle. Salva una finestra come file "
                    "di spazio di lavoro e mettilo nel repository del tuo progetto."],
        "icons_title": "Vedi cosa gira e dove",
        "icons_text": "Ogni scheda e ogni pannello portano l’icona del programma che ci gira dentro. Dividi "
                      "una scheda e si apre a ventaglio, un riquadro per pannello. Queste sono {shown} delle "
                      "{total} icone incluse; al prompt, Lyn usa quella del tuo progetto.",
        "icons_label": "Scrivi un comando o scegli un’icona",
        "fast_title": "La risposta arriva prima che il suono faccia un centimetro",
        "fast_text": "I programmi fanno domande al terminale tutto il giorno: dov’è il cursore, che colore è "
                     "questo. Lyn risponde in 27 microsecondi. In quel tempo il tuono percorre 9 millimetri. "
                     "Ecco fin dove arriva mentre ogni terminale ci pensa.",
        "fast_chart": "Distanza percorsa dal suono prima che ogni terminale risponda",
        "fast_bars": [("Lyn, 27 µs", "9 mm"), ("Ghostty, 44 µs", "15 mm"), ("Rex, 47 µs", "16 mm")],
        "fast_notes": ["Dall’avvio a una shell pronta per scrivere passano 141 millisecondi.",
                       "Nello stampare 20.000 righe è un pareggio. Tutti e tre finiscono a meno di 3 "
                       "millisecondi l’uno dall’altro.",
                       "Mediane, con i tre a turno sullo stesso Mac."],
        "fast_link": "Come è stato misurato, con i dati grezzi",
        "look_title": ["Scuro al crepuscolo,", "chiaro al mattino"],
        "look_text": "Lyn segue il tuo Mac tra chiaro e scuro, oppure resta su quello che scegli.",
        "look_drag": "Trascina sul campo.",
        "look_label": "Confronta l’aspetto scuro e quello chiaro",
        "look_light": "Lyn con tre schede in una barra arrotondata e tre pannelli: un git log, vim con il suo"
                      " sfondo scuro e un’esecuzione dei test",
        "look_dark": "La stessa finestra di Lyn con l’aspetto scuro",
        "sync_title": "Scrivi una volta, esegui in ogni pannello",
        "sync_text": "Premi ⌘⇧I e ciò che scrivi va in tutti i pannelli della scheda, finché non lo premi di "
                     "nuovo. Prova: fai clic su un pannello e scrivi.",
        "synced": "Sinc.",
        "sync_label": "Comando per {folder}",
        "more": [("Chiedi un secondo parere",
                  "⌘⇧E prende la risposta di un pannello e la sottopone all’agente in un altro, chiedendogli "
                  "se è corretta."),
                 ("Prendi un pannello e spostalo",
                  "Trascina un pannello dall’intestazione per scambiarlo con un altro, agganciarlo a un lato "
                  "o dargli un’intera colonna.")],
        "just_title": "Le cose che un terminale dovrebbe fare e basta",
        "just": ["Immagini in linea ed emoji a colori, bandiere e 👩‍💻 compresi",
                 "Il protocollo di tastiera di Kitty, così Maiuscole-A capo arriva a Claude Code",
                 "Un registro dei comandi con il risultato di ogni comando e quanto ha impiegato",
                 "Una notifica quando un comando lungo finisce in un pannello che non vedi",
                 "Una ricerca che trova le corrispondenze anche tra righe a capo e in tutto lo storico",
                 "I comandi diventano verdi mentre li scrivi, appena zsh può eseguirli",
                 "Bracketed paste, con un’anteprima prima di incollare più righe",
                 "Dodici lingue, italiano compreso"],
        "keys_title": "Tutto dalla tastiera",
        "keys": [("⌘ T", "Nuova scheda"),
                 ("⌘ D", "Dividi a destra"),
                 ("⌘ ⇧ D", "Dividi sotto"),
                 ("⌘ ⇧ ↩", "Ingrandisci un pannello"),
                 ("⌘ P", "Palette dei comandi"),
                 ("⌘ F", "Cerca nello storico"),
                 ("⌘ G", "Pannello Git"),
                 ("⌘ ⇧ H", "Registro dei comandi")],
        "private_title": ["Nulla lascia", "il tuo Mac"],
        "private": ["Niente account, niente telemetria, niente viste web. Lyn va online quando controlli gli "
                    "aggiornamenti e, per il resto, solo se gli permetti di scaricare le icone dai siti web "
                    "dei tuoi progetti.",
                    "Lyn è gratuito, con licenza MIT e senza versione a pagamento. Peter Theill l’ha creato "
                    "in Danimarca come proprio terminale, e il codice è lì perché tu possa farne il tuo."],
        "private_link": "Leggi l’informativa sulla privacy",
        "end_title": ["Tranquillo, veloce,", "tuo"],
        "end_note": "Versione {version}, gratis, per macOS 12 o successivo",
    },
    "faq_title": "Domande e risposte",
    "faq": [
        ("Quanto costa Lyn?", "Niente. Lyn è gratuito e open source con licenza MIT, senza account e senza versione "
                              "a pagamento."),
        ("Su quali Mac funziona?", "macOS 12 Monterey o successivo, su Apple Silicon e Intel. L’app è firmata con "
                                   "Developer ID e notarizzata da Apple, quindi si apre senza avvisi."),
        ("Come lo tengo aggiornato?", "Scegli Lyn › Controlla aggiornamenti…. Quando dai l’OK, Lyn scarica la nuova "
                                      "versione, ne verifica la firma, la sostituisce e si riavvia, e le tue shell "
                                      "continuano a girare. Con Homebrew, brew upgrade --cask lyn fa lo stesso."),
        ("La mia configurazione della shell funzionerà ancora?", "Sì. Lyn avvia la tua shell di login con la tua "
                                                                 "configurazione e non la modifica. zsh ha il registro "
                                                                 "dei comandi e la colorazione dei comandi senza "
                                                                 "configurare nulla, fish 4 funziona da solo e bash ha "
                                                                 "bisogno di una riga in .bashrc (vedi Supporto)."),
        ("Funziona con Claude Code?", "Sì. Claude Code ha la sua icona nella scheda e nel pannello, Maiuscole-A capo "
                                      "funziona grazie al protocollo di tastiera di Kitty e Lyn trasforma le "
                                      "richieste di attenzione di Claude in notifiche di macOS."),
        ("Cosa manca?", "Lyn è alla versione 0.5 e si comporta come tale. La grafica Kitty e le immagini Sixel non ci "
                        "sono ancora, e la scrittura da destra a sinistra e gli altri sistemi di scrittura complessi "
                        "vanno ancora migliorati."),
        ("Chi lo fa?", "Peter Theill, in Danimarca, come suo terminale di tutti i giorni. Lyn fa parte di Lokal, "
                       "piccole app che tengono i tuoi dati sul tuo dispositivo."),
    ],
    "faq_more": f'Qualcos’altro? Vedi <a href="/support">Supporto</a> o apri una issue su <a href="{REPO}/issues">GitHub</a>.',
    "footer_tagline": "Un terminale tranquillo e veloce per Mac.",
    "privacy_seo_title": "Privacy di Lyn – niente account, telemetria o rete",
    "privacy_seo_description": "Lyn non raccoglie nulla: niente account né statistiche, nessuna richiesta di rete oltre a quelle che"
                               " chiedi tu. Tutto resta sul tuo Mac.",
    "privacy_title": "Informativa sulla privacy",
    "privacy_lead": "In breve: Lyn non raccoglie nulla su di te. Non ha account, telemetria né un server suo.",
    "privacy_body": [
        ("Cosa invia Lyn in rete", [
            "Niente di sua iniziativa. Quando scegli Lyn › Controlla aggiornamenti…, Lyn chiede a GitHub la "
            "versione più recente e, se dai l’OK, la scarica da GitHub. Se non attivi l’opzione qui sotto, è "
            "l’unica connessione che Lyn fa, e vale per essa l’<a "
            "href=\"https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement\">informativa"
            " sulla privacy</a> di GitHub.",
            "«Icone dai siti web dei progetti» (Impostazioni › Generali) è disattivato finché non lo attivi. Se è"
            " attivo e apri la cartella di un progetto senza icona, Lyn ne scarica una dal sito web indicato nei "
            "file del progetto e ne conserva una copia sul tuo Mac. Quel sito vede il tuo indirizzo IP, come in "
            "ogni visita. Quando avvii un server di sviluppo, Lyn può chiedergli la sua icona; quella richiesta "
            "resta sul tuo Mac.",
            "I programmi che esegui in Lyn fanno le proprie connessioni. Lyn non le vede, non le registra e non le "
            "inoltra; disegna solo il testo che stampano.",
        ]),
        ("Cosa resta sul tuo Mac", [
            "Le tue impostazioni, lo spazio di lavoro salvato (schede, nomi, colori, divisioni e cartelle), i file di "
            "integrazione con la shell di Lyn e le icone dei programmi che aggiungi sono salvati in "
            "~/Library/Application Support/Lyn.",
            "Il registro dei comandi e l’output che cattura sono tenuti solo in memoria, per pannello, e spariscono "
            "quando chiudi il pannello o esci da Lyn.",
            "Il processo di supporto delle shell, lyn-host, tiene in memoria gli ultimi 4 MB di output di ogni shell, "
            "così Lyn può mostrarli di nuovo quando lo riapri. Una shell a cui nessuno si ricollega entro 10 minuti "
            "viene chiusa, e il suo output con lei.",
            "La tua shell può tenere una propria cronologia, come in qualsiasi terminale.",
        ]),
        ("Come è protetto Lyn", [
            "Lyn è firmato con un Developer ID di Apple e notarizzato da Apple, così il tuo Mac può verificare che sia "
            "l’app che abbiamo fatto noi e che nessuno l’abbia modificata.",
            "lyn-host serve solo il tuo Lyn: lo stesso utente sul Mac e un processo che macOS conferma essere firmato "
            "dallo sviluppatore di Lyn con l’identificatore di bundle di Lyn. Nessun altro programma può avviare shell "
            "tramite lyn-host.",
            "Un aggiornamento viene installato solo se è firmato dallo sviluppatore di Lyn e accettato da Gatekeeper.",
            "macOS ti chiede il permesso prima che i programmi in Lyn accedano a cartelle protette, alla fotocamera, "
            "al microfono o ad altre app, e decidi tu.",
            f"Se trovi un problema di sicurezza, scrivi a {M}.",
        ]),
        ("Download", [
            "Lyn si scarica da GitHub, direttamente o tramite Homebrew, secondo i loro termini. GitHub conta quante "
            "volte viene scaricato un file di una release, senza dirci chi l’ha scaricato.",
        ]),
        ("Questo sito", [
            "Questo sito non usa cookie e non ha statistiche né tracciamento. È servito da Cloudflare.",
        ]),
        ("Contatti", [f"Per domande sulla privacy scrivi a {M}."]),
    ],
    "support_seo_title": "Supporto di Lyn – aiuto con il terminale open source per Mac",
    "support_seo_description": "Aiuto con Lyn per Mac: accesso alle cartelle, bash, icone dei programmi, notifiche "
                               "di Claude Code, font, il tasto Opzione e dove Lyn salva i suoi file.",
    "support_title": "Supporto",
    "support_lead": f'Lyn è open source, quindi domande e bug è meglio segnalarli come issue su '
                    f'<a href="{REPO}/issues">GitHub</a>, dove anche altri possono trovare la risposta. Puoi anche '
                    f'scrivere a {M}.',
    "contact_issues": "Bug, domande e idee",
    "contact_mail": "Tutto ciò che preferisci non pubblicare",
    "support_faq": [
        ("macOS chiede se Lyn può aprire una cartella", [
            "I programmi che esegui in Lyn chiedono l’accesso alle cartelle protette tramite Lyn, per questo macOS "
            "nomina Lyn. Scegli Consenti per le cartelle in cui lavori. Puoi cambiarlo in seguito in Impostazioni di "
            "Sistema › Privacy e sicurezza › File e cartelle."]),
        ("Il registro dei comandi in bash", [
            "zsh non richiede configurazione e fish 4 funziona da solo. Per bash, aggiungi questa riga a ~/.bashrc:",
            "<code>[[ $TERM_PROGRAM == Lyn ]] &amp;&amp; source \"$HOME/Library/Application Support/Lyn/shell/lyn.bash\"</code>"]),
        ("Dare un’icona a un programma", [
            "Lyn prende l’icona dell’app in cui si trova un programma, o di un’app installata con il nome del "
            "programma. Per tutto il resto, metti un PNG con il nome del programma (per esempio <code>htop.png</code>) "
            "in ~/Library/Application Support/Lyn/icons. Compare dopo aver riavviato Lyn."]),
        ("Notifiche da Claude Code", [
            "In Claude Code, scegli /config › notifications › iTerm2 (OSC 9). Da quel momento Lyn mostra una notifica "
            "di macOS quando Claude ha bisogno di te in un pannello che non stai guardando, e con un clic ci arrivi."]),
        ("Cambiare il font", [
            "Aggiungi <code>font_family = \"JetBrains Mono\"</code> (o qualsiasi famiglia installata) a "
            "~/Library/Application Support/Lyn/config.toml. Lyn usa Menlo quando non trova il font. La dimensione del "
            "testo si cambia con ⌘+ e ⌘−."]),
        ("Il tasto Opzione come Meta", [
            "Apri Impostazioni (⌘,) e attiva «Usa Opzione come Alt» in Tastiera se usi le scorciatoie Meta in Emacs o nella tua "
            "shell."]),
        ("Dove sono finite le mie shell?", [
            "Dopo che Lyn si è chiuso, il suo processo di supporto tiene le tue shell per 10 minuti. Riapri Lyn entro "
            "quel tempo e ogni pannello torna com’era; dopo, i pannelli ripartono da zero nelle loro cartelle "
            "salvate."]),
    ],
    "notfound_title": "Pagina non trovata",
    "notfound_text": "La pagina che cerchi è stata spostata o non è mai esistita.",
    "notfound_home": "Vai alla pagina iniziale",
}
