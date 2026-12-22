# French website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come from build_website.
# build_website.french() adds the no-break spaces before : ; ! ? and inside « ».
T = {
    "lang": "fr", "locale": "fr_FR", "prefix": "/fr/",
    "title": "Lyn – un terminal open source, calme et rapide, pour Mac",
    "description": "Lyn est un terminal gratuit et open source pour macOS, écrit en Rust : vraies icônes des "
                   "programmes dans les onglets, shells qui survivent aux redémarrages.",
    "og_tagline": "Un terminal calme et rapide pour Mac.",
    "nav": [("#fonctions", "Fonctions"), ("#confidentialite", "Confidentialité"), ("#questions", "Questions")],
    "support": "Assistance", "privacy": "Confidentialité", "nav_label": "Menu principal", "lang_label": "Langue",
    "github": "GitHub",
    "field": {
        "title_lines": ["L’éclair sans", "le tonnerre."],
        "lead": "Lyn est un terminal pour Mac. Il répond en 27 microsecondes, garde vos shells en vie quand "
                "il quitte, et ne fait de bruit ni pour l’un ni pour l’autre.",
        "download": "Télécharger pour Mac",
        "brew": "Copier la commande Homebrew",
        "brew_done": "Commande copiée",
        "quit": "Quitter Lyn",
        "open": "Ouvrir Lyn",
        "closed": "Lyn a quitté. Les trois shells tournent toujours, et le serveur de développement continue "
                  "de répondre.",
        "closed_one": "Lyn a quitté. Les trois shells tournent toujours, et le serveur de développement a "
                      "répondu à 1 requête de plus.",
        "closed_many": "Lyn a quitté. Les trois shells tournent toujours, et le serveur de développement a "
                       "répondu à {n} requêtes de plus.",
        "word": "Les Danois ont un mot pour ce ciel. Kornmod : des éclairs d’été trop lointains pour qu’on "
                "les entende, au-dessus de l’orge, à la fin du mois d’août. Lyn est le mot pour l’éclair "
                "lui-même.",
        "survive_title": "Quittez. Rouvrez. Ça tourne encore.",
        "survive": ["Un petit processus auxiliaire garde vos shells en vie quand Lyn quitte, plante ou se met"
                    " à jour. Rouvrez Lyn dans les dix minutes et chaque volet revient avec sa sortie : vim, "
                    "le serveur de développement, l’agent laissé au milieu d’une phrase.",
                    "Onglets, noms, couleurs, divisions et dossiers reviennent aussi. Enregistrez une fenêtre"
                    " dans un fichier d’espace de travail et ajoutez-le au dépôt de votre projet."],
        "icons_title": "Voyez ce qui tourne où",
        "icons_text": "Chaque onglet et chaque volet porte l’icône du programme qui y tourne. Divisez un "
                      "onglet et il déploie une carte par volet. Voici {shown} des {total} icônes intégrées ;"
                      " à l’invite, Lyn prend celle de votre projet.",
        "icons_label": "Tapez une commande ou choisissez une icône",
        "fast_title": "La réponse arrive avant que le son ait fait un centimètre",
        "fast_text": "Les programmes interrogent le terminal toute la journée : où est le curseur, quelle est"
                     " cette couleur. Lyn répond en 27 microsecondes. Pendant ce temps, le tonnerre parcourt "
                     "9 millimètres. Voici jusqu’où il va pendant que chaque terminal réfléchit.",
        "fast_chart": "Distance parcourue par le son avant la réponse de chaque terminal",
        "fast_bars": [("Lyn, 27 µs", "9 mm"), ("Ghostty, 44 µs", "15 mm"), ("Rex, 47 µs", "16 mm")],
        "fast_notes": ["Du lancement à un shell prêt pour votre saisie, il faut 141 millisecondes.",
                       "Pour afficher 20 000 lignes, c’est l’égalité. Les trois finissent à moins de 3 "
                       "millisecondes d’écart.",
                       "Médianes, les trois tournant à tour de rôle sur le même Mac."],
        "fast_link": "Comment c’est mesuré, avec les chiffres bruts",
        "look_title": ["Sombre au crépuscule,", "clair au matin"],
        "look_text": "Lyn suit votre Mac entre clair et sombre, ou reste sur celui que vous choisissez.",
        "look_drag": "Faites glisser sur le champ.",
        "look_label": "Comparer les apparences sombre et claire",
        "look_light": "Lyn avec trois onglets dans une barre arrondie et trois volets : un git log, vim avec "
                      "son propre fond sombre, et une série de tests",
        "look_dark": "La même fenêtre de Lyn en apparence sombre",
        "sync_title": "Tapez une fois, exécutez dans chaque volet",
        "sync_text": "Appuyez sur ⌘⇧I et ce que vous tapez va dans tous les volets de l’onglet, jusqu’à ce "
                     "que vous appuyiez de nouveau. Essayez : cliquez sur un volet et tapez.",
        "synced": "Sync",
        "sync_label": "Commande pour {folder}",
        "more": [("Demandez un second avis",
                  "⌘⇧E prend la réponse d’un volet et la soumet à l’agent d’un autre, en lui demandant si "
                  "elle est juste."),
                 ("Prenez un volet et déplacez-le",
                  "Faites glisser un volet par son en-tête pour l’échanger avec un autre, l’ancrer sur un "
                  "côté ou lui donner toute une colonne.")],
        "just_title": "Ce qu’un terminal devrait faire, tout simplement",
        "just": ["Images dans le texte et emoji en couleur, drapeaux et 👩‍💻 compris",
                 "Le protocole clavier de Kitty, pour que Maj-Retour arrive jusqu’à Claude Code",
                 "Un journal des commandes avec le résultat de chaque commande et sa durée",
                 "Une notification quand une longue commande se termine dans un volet que vous ne voyez pas",
                 "Une recherche qui trouve les correspondances à travers les lignes repliées et dans tout "
                 "l’historique",
                 "Les commandes passent au vert pendant la saisie, dès que zsh peut les exécuter",
                 "Le collage encadré (bracketed paste), avec un aperçu avant de coller plusieurs lignes",
                 "Douze langues, dont le français"],
        "keys_title": "Tout depuis le clavier",
        "keys": [("⌘ T", "Nouvel onglet"),
                 ("⌘ D", "Diviser à droite"),
                 ("⌘ ⇧ D", "Diviser en dessous"),
                 ("⌘ ⇧ ↩", "Agrandir un volet"),
                 ("⌘ P", "Palette de commandes"),
                 ("⌘ F", "Chercher dans l’historique"),
                 ("⌘ G", "Volet Git"),
                 ("⌘ ⇧ H", "Journal des commandes")],
        "private_title": ["Rien ne quitte", "votre Mac"],
        "private": ["Pas de compte, pas de télémétrie, pas de vue web. Lyn se connecte quand vous recherchez "
                    "des mises à jour, et sinon seulement si vous l’autorisez à télécharger les icônes des "
                    "sites web de vos projets.",
                    "Lyn est gratuit, sous licence MIT, sans offre payante. Peter Theill l’a créé au Danemark"
                    " pour en faire son propre terminal, et le code source est là pour que vous en fassiez le"
                    " vôtre."],
        "private_link": "Lire la politique de confidentialité",
        "end_title": ["Calme, rapide,", "à vous"],
        "end_note": "Version {version}, gratuit, pour macOS 12 ou ultérieur",
    },
    "faq_title": "Questions et réponses",
    "faq": [
        ("Combien coûte Lyn ?", "Rien. Lyn est gratuit et open source sous licence MIT, sans compte ni version "
                                "payante."),
        ("Sur quels Mac fonctionne-t-il ?", "macOS 12 Monterey ou ultérieur, sur Apple Silicon et Intel. L’app est "
                                            "signée avec un Developer ID et notariée par Apple, elle s’ouvre donc sans "
                                            "avertissement."),
        ("Comment le garder à jour ?", "Choisissez Lyn › Rechercher les mises à jour…. Avec votre accord, Lyn télécharge la "
                                       "nouvelle version, vérifie sa signature, la met en place et redémarre, et vos "
                                       "shells continuent de tourner. Avec Homebrew, brew upgrade --cask lyn fait la "
                                       "même chose."),
        ("Ma configuration de shell fonctionnera-t-elle encore ?", "Oui. Lyn lance votre shell de connexion avec votre "
                                                                   "propre configuration et ne la modifie pas. zsh a "
                                                                   "le journal des commandes et la coloration des "
                                                                   "commandes sans rien configurer, fish 4 fonctionne "
                                                                   "tout seul, et bash a besoin d’une ligne dans "
                                                                   ".bashrc (voir Assistance)."),
        ("Est-ce que ça marche avec Claude Code ?", "Oui. Claude Code a sa propre icône dans l’onglet et le volet, "
                                                    "Maj-Retour fonctionne grâce au protocole clavier de Kitty, et Lyn "
                                                    "transforme les demandes d’attention de Claude en notifications "
                                                    "macOS."),
        ("Qu’est-ce qui manque ?", "Lyn en est à la version 0.5 et se comporte comme tel. Les graphismes Kitty et les "
                                   "images Sixel ne sont pas encore là, et l’écriture de droite à gauche comme les "
                                   "autres écritures complexes demandent encore du travail."),
        ("Qui le fait ?", "Peter Theill, au Danemark, comme son propre terminal de tous les jours. Lyn fait partie de "
                          "Lokal, de petites apps qui gardent vos données sur votre appareil."),
    ],
    "faq_more": f'Autre chose ? Consultez la page <a href="/support">Assistance</a> ou ouvrez une issue sur '
                f'<a href="{REPO}/issues">GitHub</a>.',
    "footer_tagline": "Un terminal calme et rapide pour Mac.",
    "privacy_seo_title": "Confidentialité de Lyn – sans compte, télémétrie ni réseau",
    "privacy_seo_description": "Lyn ne collecte rien : pas de compte, pas d’analytics, aucune requête réseau hormis celles que vous "
                               "demandez. Tout reste sur votre Mac.",
    "privacy_title": "Politique de confidentialité",
    "privacy_lead": "En bref : Lyn ne collecte rien sur vous. Il n’a ni compte, ni télémétrie, ni serveur à lui.",
    "privacy_body": [
        ("Ce que Lyn envoie sur le réseau", [
            "Rien de lui-même. Quand vous choisissez Lyn › Rechercher les mises à jour…, Lyn demande à GitHub la "
            "dernière version et, avec votre accord, la télécharge depuis GitHub. Si vous n’activez pas l’option "
            "ci-dessous, c’est la seule connexion que Lyn établit, et la <a "
            "href=\"https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement\">déclaration"
            " de confidentialité</a> de GitHub s’y applique.",
            "« Icônes des sites web de projets » (Réglages › Général) est désactivé tant que vous ne l’activez "
            "pas. S’il est activé et que vous ouvrez un dossier de projet sans icône, Lyn en télécharge une "
            "depuis le site web indiqué dans les fichiers du projet et en garde une copie sur votre Mac. Ce site "
            "voit votre adresse IP, comme lors de toute visite. Quand vous lancez un serveur de développement, "
            "Lyn peut lui demander son icône ; cette requête reste sur votre Mac.",
            "Les programmes que vous lancez dans Lyn établissent leurs propres connexions. Lyn ne les voit pas, ne les "
            "enregistre pas et ne les relaie pas ; il dessine seulement le texte qu’ils affichent.",
        ]),
        ("Ce qui reste sur votre Mac", [
            "Vos réglages, l’espace de travail enregistré (onglets, noms, couleurs, divisions et dossiers), les "
            "fichiers d’intégration au shell de Lyn et les icônes de programmes que vous ajoutez sont conservés dans "
            "~/Library/Application Support/Lyn.",
            "Le journal des commandes et la sortie qu’il capture sont gardés en mémoire uniquement, par volet, et "
            "disparaissent quand le volet se ferme ou que Lyn quitte.",
            "Le processus auxiliaire, lyn-host, garde en mémoire les 4 derniers MB de sortie de chaque shell pour "
            "qu’un Lyn rouvert puisse les afficher à nouveau. Un shell auquel personne ne se rattache dans les "
            "10 minutes est fermé, et sa sortie avec lui.",
            "Votre shell peut tenir son propre historique, comme dans n’importe quel terminal.",
        ]),
        ("Comment Lyn est protégé", [
            "Lyn est signé avec un Developer ID Apple et notarié par Apple, pour que votre Mac puisse vérifier qu’il "
            "s’agit bien de l’app que nous avons faite et que personne ne l’a modifiée.",
            "lyn-host ne sert que votre propre Lyn : le même utilisateur sur le Mac, et un processus dont macOS "
            "confirme qu’il est signé par le développeur de Lyn avec l’identifiant de paquet de Lyn. Aucun autre "
            "programme ne peut lancer de shells par son intermédiaire.",
            "Une mise à jour n’est installée que si elle est signée par le développeur de Lyn et acceptée par "
            "Gatekeeper.",
            "macOS vous demande votre accord avant que les programmes dans Lyn accèdent à des dossiers protégés, à la "
            "caméra, au micro ou à d’autres apps, et c’est vous qui décidez.",
            f"Si vous trouvez un problème de sécurité, écrivez à {M}.",
        ]),
        ("Téléchargements", [
            "Lyn se télécharge depuis GitHub, directement ou via Homebrew, selon leurs propres conditions. GitHub "
            "compte combien de fois un fichier de version est téléchargé, sans nous dire qui l’a téléchargé.",
        ]),
        ("Ce site web", [
            "Ce site ne dépose aucun cookie et n’a ni mesure d’audience ni pistage. Il est servi par Cloudflare.",
        ]),
        ("Contact", [f"Pour toute question sur la confidentialité, écrivez à {M}."]),
    ],
    "support_seo_title": "Assistance Lyn – aide pour le terminal open source pour Mac",
    "support_seo_description": "Aide pour Lyn sur Mac : accès aux dossiers, intégration bash, icônes, notifications "
                               "de Claude Code, polices, touche Option et où Lyn range ses fichiers.",
    "support_title": "Assistance",
    "support_lead": f'Lyn est open source : le mieux est donc de poser vos questions et de signaler les bugs dans les '
                    f'<a href="{REPO}/issues">issues GitHub</a>, où d’autres trouveront aussi la réponse. Vous pouvez '
                    f'aussi écrire à {M}.',
    "contact_issues": "Bugs, questions et idées",
    "contact_mail": "Ce que vous préférez ne pas publier",
    "support_faq": [
        ("macOS demande si Lyn peut ouvrir un dossier", [
            "Les programmes que vous lancez dans Lyn demandent l’accès aux dossiers protégés par l’intermédiaire de "
            "Lyn, c’est donc Lyn que macOS nomme. Choisissez « Autoriser » pour les dossiers où vous travaillez. Vous "
            "pourrez changer cela plus tard dans Réglages Système › Confidentialité et sécurité › Fichiers et "
            "dossiers."]),
        ("Le journal des commandes dans bash", [
            "zsh ne demande aucune configuration et fish 4 fonctionne tout seul. Pour bash, ajoutez cette ligne à "
            "~/.bashrc :",
            "<code>[[ $TERM_PROGRAM == Lyn ]] &amp;&amp; source \"$HOME/Library/Application Support/Lyn/shell/lyn.bash\"</code>"]),
        ("Donner une icône à un programme", [
            "Lyn prend l’icône de l’app dans laquelle se trouve un programme, ou d’une app installée qui porte le nom "
            "du programme. Pour le reste, placez un PNG au nom du programme (par exemple <code>htop.png</code>) dans "
            "~/Library/Application Support/Lyn/icons. Il apparaît après un redémarrage de Lyn."]),
        ("Notifications de Claude Code", [
            "Dans Claude Code, choisissez /config › notifications › iTerm2 (OSC 9). Lyn affiche alors une "
            "notification macOS quand Claude a besoin de vous dans un volet que vous ne regardez pas, et un clic "
            "dessus vous y amène."]),
        ("Changer de police", [
            "Ajoutez <code>font_family = \"JetBrains Mono\"</code> (ou toute autre famille installée) à "
            "~/Library/Application Support/Lyn/config.toml. Lyn utilise Menlo s’il ne trouve pas la police. La taille "
            "du texte se règle avec ⌘+ et ⌘−."]),
        ("La touche Option comme Meta", [
            "Ouvrez les Réglages (⌘,) et activez « Utiliser Option comme Alt » sous Clavier si vous utilisez des "
            "raccourcis Meta dans Emacs ou dans votre shell."]),
        ("Où sont passés mes shells ?", [
            "Après la fermeture de Lyn, son processus auxiliaire garde vos shells pendant 10 minutes. Rouvrez Lyn dans "
            "ce délai et chaque volet revient tel quel ; ensuite, les volets repartent de zéro dans leurs dossiers "
            "enregistrés."]),
    ],
    "notfound_title": "Page introuvable",
    "notfound_text": "La page que vous cherchez a été déplacée ou n’a jamais existé.",
    "notfound_home": "Aller à la page d’accueil",
}
