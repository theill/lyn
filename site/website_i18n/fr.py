# French website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come from build_website.
# build_website.french() adds the no-break spaces before : ; ! ? and inside « ».
T = {
    "lang": "fr", "locale": "fr_FR", "prefix": "/fr/",
    "title": "Lyn – un terminal open source, calme et rapide, pour Mac",
    "description": "Lyn est un terminal gratuit et open source pour macOS, écrit en Rust : vraies icônes des "
                   "programmes dans les onglets, shells qui survivent aux redémarrages.",
    "og_tagline": "Un terminal calme et rapide pour Mac.",
    "og_lines": ["Un terminal calme", "et rapide pour Mac."],
    "nav": [("#fonctions", "Fonctions"), ("#confidentialite", "Confidentialité"), ("#questions", "Questions")],
    "support": "Assistance", "privacy": "Confidentialité", "nav_label": "Menu principal", "lang_label": "Langue",
    "github": "GitHub",
    "eyebrow": "Pour Mac · Open source",
    "promise": "Un terminal calme et rapide.",
    "lead": "Lyn garde la fenêtre calme et met en avant ce qui s’y exécute. Chaque onglet et chaque volet affiche la "
            "vraie icône de son programme, vos shells continuent de tourner quand Lyn quitte, et rien ne quitte votre "
            "Mac. Lyn signifie « éclair » en danois.",
    "download": "Télécharger pour Mac", "download_sub": "Gratuit · version {version}",
    "source": "Voir le code source", "source_sub": "Licence MIT, sur GitHub",
    "or_brew": "Ou avec Homebrew",
    "copy": "Copier", "copied": "Copié",
    "requirements": "macOS 12 ou ultérieur · Apple Silicon et Intel · signé et notarié par Apple",
    "shot_alt": {
        "hero-light": "Lyn avec trois onglets dans une barre arrondie et trois volets : un git log, vim avec son "
                      "propre fond sombre, et une série de tests",
        "hero-dark": "La même fenêtre de Lyn en apparence sombre",
        "agents": "Claude Code dans un volet, avec l’icône de Claude dans l’onglet et dans l’en-tête du volet ; une "
                  "image et des emoji en couleur dans l’autre",
        "quit": "Lyn demande « Quitter Lyn ? » : une commande tourne encore, et Lyn garde vos shells dix minutes après "
                "avoir quitté",
    },
    "icons_kicker": "Onglets et volets",
    "icons_title": "Voyez ce qui tourne où.",
    "icons_text": "Chaque onglet porte le nom de ce qui s’y exécute, avec l’icône de ce programme. Lancez claude et "
                  "vous obtenez celle de Claude ; un onglet à trois volets déploie trois petites cartes, une par "
                  "volet.",
    "icons_points": ["Les icônes viennent de l’app du programme, ou d’un PNG que vous déposez dans le dossier "
                     "d’icônes de Lyn",
                     "Chaque volet est une carte arrondie, avec un en-tête pour le diviser, l’agrandir et le fermer",
                     "Les volets inactifs sont estompés, pour que celui où vous tapez ressorte",
                     "Les divisions restent égales jusqu’à ce que vous déplaciez vous-même un séparateur, jusqu’à "
                     "32 volets par onglet"],
    "survive_kicker": "Les shells survivent",
    "survive_title": "Quittez. Rouvrez. Ça tourne encore.",
    "survive_text": "Un petit processus auxiliaire garde vos shells en vie quand Lyn quitte, plante ou se met à jour. "
                    "Rouvrez Lyn et chaque volet revient avec sa sortie : vim, votre serveur de développement et "
                    "l’agent que vous avez laissé au milieu d’une phrase sont là où vous les aviez laissés.",
    "survive_points": ["Onglets, noms, couleurs, divisions et dossiers reviennent d’eux-mêmes",
                       "Les 4 derniers MB de sortie de chaque shell s’affichent à nouveau",
                       "Une mise à jour redémarre Lyn sans fermer un seul shell",
                       "Enregistrez une fenêtre dans un fichier d’espace de travail et ajoutez-le au dépôt de votre "
                       "projet"],
    "fast_kicker": "Rapide, et mesuré",
    "fast_title": "Écrit en Rust, dessiné avec Metal.",
    "fast_text": "Lyn lit votre shell sur son propre thread, ne redessine que ce qui a changé, et répond aux questions "
                 "d’un programme depuis le thread qui les a lues. Lyn, Ghostty et Rex ont tourné à tour de rôle sur "
                 "le même Mac ; voici les médianes.",
    "stats": [("27 µs", "pour répondre à la question d’un programme au terminal. Ghostty a mis 44 µs, Rex 47 µs."),
              ("141 ms", "du lancement à un shell prêt pour votre saisie."),
              ("Égalité", "pour afficher 20 000 lignes : les trois à moins de 3 ms l’un de l’autre.")],
    "fast_link": "Comment c’est mesuré, avec les chiffres bruts",
    "look_kicker": "Clair et sombre",
    "look_title": "Les programmes choisissent la couleur.",
    "look_text": "Lyn suit votre Mac entre clair et sombre, ou reste sur celui que vous choisissez. Un programme qui "
                 "occupe tout le volet et peint son propre fond, comme vim avec un thème sombre, en remplit toute sa "
                 "carte, en-tête compris.",
    "look_points": ["San Francisco pour l’interface, Menlo ou la police de votre choix pour le terminal",
                    "Six couleurs discrètes pour marquer un onglet, et rien d’autre qui crie",
                    "Des réglages natifs et une barre des menus native avec toutes les commandes"],
    "keys_kicker": "Le clavier d’abord",
    "keys_title": "Tout est à un raccourci près.",
    "keys": [(["⌘", "T"], "Nouvel onglet"), (["⌘", "D"], "Diviser à droite"), (["⌘", "⇧", "D"], "Diviser en dessous"),
             (["⌘", "⇧", "↩"], "Agrandir un volet"), (["⌘", "P"], "Palette de commandes"),
             (["⌘", "F"], "Chercher dans l’historique"), (["⌘", "G"], "Volet Git"),
             (["⌘", "⇧", "H"], "Journal des commandes")],
    "more_kicker": "Et aussi",
    "more_title": "Ce qu’un terminal devrait faire, tout simplement.",
    "more_points": ["Images dans le texte et emoji en couleur, drapeaux et 👩‍💻 compris",
                    "Le protocole clavier de Kitty, pour que Maj-Retour arrive jusqu’à Claude Code",
                    "Un journal des commandes avec le résultat de chaque commande et sa durée",
                    "Une notification quand une longue commande se termine dans un volet que vous ne voyez pas",
                    "Une recherche qui trouve les correspondances à travers les lignes repliées et dans tout "
                    "l’historique",
                    "Plusieurs fenêtres ; déplacez un onglet dans une nouvelle, shells compris",
                    "Déposez des fichiers sur la fenêtre pour taper leurs chemins",
                    "Les commandes passent au vert pendant la saisie, dès que zsh peut les exécuter",
                    "Le collage encadré (bracketed paste), avec un aperçu avant de coller plusieurs lignes"],
    "private_kicker": "Confidentialité",
    "private_title": "Pas de compte. Pas de télémétrie. Pas de réseau.",
    "private_text": "Lyn ne fait aucune requête réseau de lui-même. Il demande à GitHub s’il existe une version plus "
                    "récente quand vous choisissez « Rechercher les mises à jour », et à aucun autre moment, sauf si vous"
                    " l’autorisez à télécharger les icônes des sites web de vos projets. Ce que vous tapez et ce "
                    "qu’affichent vos programmes reste entre vous et eux.",
    "private_facts": ["Pas de compte, pas de mesure d’audience, pas de vues web",
                      "Le journal des commandes reste en mémoire et disparaît à la fermeture du volet",
                      "Le processus auxiliaire des shells ne répond qu’à un Lyn signé par le développeur de Lyn",
                      "Les mises à jour sont vérifiées par la signature de Lyn et par Gatekeeper avant d’être "
                      "installées"],
    "private_link": "Lire la politique de confidentialité",
    "price_title": "Un terminal, pas un abonnement.",
    "price_lines": ["Lyn est gratuit, et open source.",
                    "Pas de compte, pas d’offre payante, rien de gardé pour plus tard. Le code est sous licence MIT sur "
                    "GitHub, et tout ce qu’il contient est ce qui tourne sur votre Mac."],
    "selfware_title": "Fait pour une personne. À vous de le démonter.",
    "selfware_text": "Lyn est né comme le terminal personnel de Peter, façonné selon sa manière de travailler, et il "
                     "est devenu son terminal de tous les jours deux heures après la première ligne. Peter appelle ça "
                     "du selfware : un logiciel fait pour soi. Lyn est open source pour que vous puissiez en tirer le "
                     "vôtre : les issues et les pull requests sont les bienvenues, un fork aussi.",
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
    "cta_title": "Calme, rapide, à vous.",
    "cta_text": "Gratuit · Open source · Rien ne quitte votre Mac.",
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
