# Spanish website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come from build_website.
T = {
    "lang": "es", "locale": "es_ES", "prefix": "/es/",
    "title": "Lyn – terminal tranquilo y rápido de código abierto para Mac",
    "description": "Lyn es un terminal gratis y de código abierto para macOS, en Rust: iconos reales en pestañas "
                   "y paneles, shells que sobreviven al reinicio y sin telemetría.",
    "og_tagline": "Un terminal tranquilo y rápido para Mac.",
    "nav": [("#funciones", "Funciones"), ("#privacidad", "Privacidad"), ("#preguntas", "Preguntas")],
    "support": "Soporte", "privacy": "Privacidad", "nav_label": "Menú principal", "lang_label": "Idioma",
    "github": "GitHub",
    "field": {
        "title_lines": ["Relámpago", "sin trueno."],
        "lead": "Lyn es un terminal para Mac. Responde en 27 microsegundos, mantiene tus shells en marcha "
                "cuando se cierra y no hace ruido con ninguna de las dos cosas.",
        "download": "Descargar para Mac",
        "brew": "Copiar comando de Homebrew",
        "brew_done": "Comando copiado",
        "quit": "Salir de Lyn",
        "open": "Abrir Lyn",
        "closed": "Lyn está cerrado. Las tres shells siguen en marcha y el servidor de desarrollo sigue "
                  "respondiendo.",
        "closed_one": "Lyn está cerrado. Las tres shells siguen en marcha y el servidor de desarrollo ha "
                      "respondido a 1 petición más.",
        "closed_many": "Lyn está cerrado. Las tres shells siguen en marcha y el servidor de desarrollo ha "
                       "respondido a {n} peticiones más.",
        "word": "Los daneses tienen una palabra para este cielo. Kornmod son los relámpagos de verano que "
                "quedan demasiado lejos para oírse, sobre la cebada, a finales de agosto. Lyn es la palabra "
                "para el relámpago mismo.",
        "survive_title": "Cierra. Vuelve a abrir. Sigue en marcha.",
        "survive": ["Un pequeño ayudante mantiene vivas tus shells cuando Lyn se cierra, falla o se "
                    "actualiza. Vuelve a abrir Lyn antes de diez minutos y cada panel regresa con su salida: "
                    "vim, el servidor de desarrollo, el agente que dejaste a media frase.",
                    "También vuelven las pestañas, los nombres, los colores, las divisiones y las carpetas. "
                    "Guarda una ventana como archivo de espacio de trabajo y añádelo al repositorio de tu "
                    "proyecto."],
        "icons_title": "Mira qué se ejecuta y dónde",
        "icons_text": "Cada pestaña y cada panel llevan el icono del programa que se ejecuta dentro. Divide "
                      "una pestaña y despliega una tarjeta por panel. Estos son {shown} de los {total} iconos"
                      " incluidos; en el prompt, Lyn usa el de tu proyecto.",
        "icons_label": "Escribe un comando o elige un icono",
        "fast_title": "Respondido antes de que el sonido avance un centímetro",
        "fast_text": "Los programas le hacen preguntas al terminal todo el día: dónde está el cursor, qué "
                     "color es este. Lyn responde en 27 microsegundos. En ese tiempo, el trueno recorre 9 "
                     "milímetros. Hasta aquí llega mientras cada terminal piensa.",
        "fast_chart": "Distancia que recorre el sonido antes de que responda cada terminal",
        "fast_bars": [("Lyn, 27 µs", "9 mm"), ("Ghostty, 44 µs", "15 mm"), ("Rex, 47 µs", "16 mm")],
        "fast_notes": ["Desde que se abre hasta tener una shell lista para escribir pasan 141 milisegundos.",
                       "Al imprimir 20.000 líneas hay empate. Los tres terminan con menos de 3 milisegundos "
                       "de diferencia.",
                       "Medianas, con los tres turnándose en el mismo Mac."],
        "fast_link": "Cómo se midió, con los datos en bruto",
        "look_title": ["Oscuro al anochecer,", "claro por la mañana"],
        "look_text": "Lyn sigue a tu Mac entre el modo claro y el oscuro, o se queda en el que elijas.",
        "look_drag": "Arrastra sobre el campo.",
        "look_label": "Comparar el aspecto oscuro y el claro",
        "look_light": "Lyn con tres pestañas en una barra redondeada y tres paneles: un git log, vim con su "
                      "propio fondo oscuro y una ejecución de pruebas",
        "look_dark": "La misma ventana de Lyn con el aspecto oscuro",
        "sync_title": "Escribe una vez, ejecuta en todos los paneles",
        "sync_text": "Pulsa ⌘⇧I y lo que escribas irá a todos los paneles de la pestaña hasta que vuelvas a "
                     "pulsarlo. Pruébalo: haz clic en un panel y escribe.",
        "synced": "Sinc.",
        "sync_label": "Comando para {folder}",
        "more": [("Pide una segunda opinión",
                  "⌘⇧E toma la respuesta de un panel y se la plantea al agente de otro, preguntándole si es "
                  "correcta."),
                 ("Coge un panel y muévelo",
                  "Arrastra un panel por su cabecera para intercambiarlo con otro, acoplarlo a un lado o "
                  "darle una columna entera.")],
        "just_title": "Lo que un terminal debería hacer sin más",
        "just": ["Imágenes en línea y emoji en color, banderas y 👩‍💻 incluidos",
                 "El protocolo de teclado de Kitty, para que Mayúsculas-Retorno llegue a Claude Code",
                 "Un registro de comandos con el resultado de cada comando y cuánto tardó",
                 "Una notificación cuando termina un comando largo en un panel que no ves",
                 "Una búsqueda que encuentra coincidencias en líneas partidas y en todo el historial",
                 "Los comandos se ponen en verde mientras los escribes, en cuanto zsh puede ejecutarlos",
                 "Bracketed paste, con una vista previa antes de pegar varias líneas",
                 "Doce idiomas, el español entre ellos"],
        "keys_title": "Todo desde el teclado",
        "keys": [("⌘ T", "Nueva pestaña"),
                 ("⌘ D", "Dividir a la derecha"),
                 ("⌘ ⇧ D", "Dividir abajo"),
                 ("⌘ ⇧ ↩", "Ampliar un panel"),
                 ("⌘ P", "Paleta de comandos"),
                 ("⌘ F", "Buscar en el historial"),
                 ("⌘ G", "Panel de Git"),
                 ("⌘ ⇧ H", "Registro de comandos")],
        "private_title": ["Nada sale", "de tu Mac"],
        "private": ["No hay cuenta, ni telemetría, ni vistas web. Lyn se conecta cuando buscas "
                    "actualizaciones y, fuera de eso, solo si le permites descargar iconos de los sitios web "
                    "de tus proyectos.",
                    "Lyn es gratis, con licencia MIT y sin versión de pago. Peter Theill lo hizo en Dinamarca"
                    " como su propio terminal, y el código está ahí para que lo hagas tuyo."],
        "private_link": "Leer la política de privacidad",
        "end_title": ["Tranquilo, rápido,", "tuyo"],
        "end_note": "Versión {version}, gratis, para macOS 12 o posterior",
    },
    "faq_title": "Preguntas y respuestas",
    "faq": [
        ("¿Cuánto cuesta Lyn?", "Nada. Lyn es gratis y de código abierto con licencia MIT, sin cuenta y sin versión "
                                "de pago."),
        ("¿En qué Mac funciona?", "macOS 12 Monterey o posterior, en Apple Silicon e Intel. La app está firmada con "
                                  "Developer ID y notarizada por Apple, así que se abre sin avisos."),
        ("¿Cómo lo mantengo al día?", "Elige Lyn › Buscar actualizaciones…. Cuando das el visto bueno, Lyn descarga la "
                                      "nueva versión, comprueba su firma, la sustituye y se reinicia, y tus shells "
                                      "siguen funcionando. Con Homebrew, brew upgrade --cask lyn hace lo mismo."),
        ("¿Seguirá funcionando mi configuración de la shell?", "Sí. Lyn abre tu shell de inicio de sesión con tu "
                                                              "propia configuración y no la modifica. zsh tiene el "
                                                              "registro de comandos y el color de los comandos sin "
                                                              "configurar nada, fish 4 funciona por sí solo y bash "
                                                              "necesita una línea en .bashrc (consulta Soporte)."),
        ("¿Funciona con Claude Code?", "Sí. Claude Code tiene su propio icono en la pestaña y en el panel, "
                                       "Mayúsculas-Retorno funciona gracias al protocolo de teclado de Kitty y Lyn "
                                       "convierte los avisos de Claude en notificaciones de macOS."),
        ("¿Qué le falta?", "Lyn está en la versión 0.5 y se comporta como tal. Todavía no hay gráficos de Kitty ni "
                           "imágenes Sixel, y la escritura de derecha a izquierda y otros sistemas de escritura "
                           "complejos necesitan trabajo."),
        ("¿Quién lo hace?", "Peter Theill, en Dinamarca, como su propio terminal de cada día. Lyn forma parte de "
                            "Lokal, apps pequeñas que guardan tus datos en tu dispositivo."),
    ],
    "faq_more": f'¿Otra cosa? Consulta <a href="/support">Soporte</a> o abre una incidencia en <a href="{REPO}/issues">GitHub</a>.',
    "footer_tagline": "Un terminal tranquilo y rápido para Mac.",
    "privacy_seo_title": "Privacidad de Lyn – sin cuenta, sin telemetría, sin red",
    "privacy_seo_description": "Lyn no recoge nada: sin cuenta, sin estadísticas y sin peticiones de red salvo las que tú pides. "
                               "Todo se queda en tu Mac.",
    "privacy_title": "Política de privacidad",
    "privacy_lead": "En resumen: Lyn no recoge nada sobre ti. No tiene cuenta, ni telemetría, ni servidor propio.",
    "privacy_body": [
        ("Lo que Lyn envía por la red", [
            "Nada por sí mismo. Cuando eliges Lyn › Buscar actualizaciones…, Lyn pregunta a GitHub por la versión"
            " más reciente y, si das el visto bueno, la descarga de GitHub. Si no activas la opción de abajo, es "
            "la única conexión que hace Lyn, y se rige por la <a "
            "href=\"https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement\">declaración"
            " de privacidad</a> de GitHub.",
            "«Iconos de los sitios web de proyectos» (Ajustes › General) está desactivado hasta que lo actives. "
            "Si está activado y abres la carpeta de un proyecto sin icono, Lyn descarga uno del sitio web que "
            "indican los archivos del proyecto y guarda una copia en tu Mac. Ese sitio ve tu dirección IP, como "
            "en cualquier visita. Cuando ejecutas un servidor de desarrollo, Lyn puede pedirle su icono; esa "
            "petición no sale de tu Mac.",
            "Los programas que ejecutas en Lyn hacen sus propias conexiones. Lyn no las ve, no las registra ni las "
            "retransmite; solo dibuja el texto que imprimen.",
        ]),
        ("Lo que se queda en tu Mac", [
            "Tus ajustes, el espacio de trabajo guardado (pestañas, nombres, colores, divisiones y carpetas), los "
            "archivos de integración con la shell de Lyn y los iconos de programas que añadas se guardan en "
            "~/Library/Application Support/Lyn.",
            "El registro de comandos y la salida que captura se guardan solo en memoria, por panel, y desaparecen "
            "cuando se cierra el panel o sales de Lyn.",
            "El ayudante de shells, lyn-host, guarda en memoria los últimos 4 MB de salida de cada shell para que "
            "Lyn pueda volver a mostrarlos cuando lo abres de nuevo. Una shell a la que nadie se vuelve a conectar en "
            "10 minutos se cierra, y su salida con ella.",
            "Tu shell puede guardar su propio historial, como en cualquier terminal.",
        ]),
        ("Cómo está protegido Lyn", [
            "Lyn está firmado con un Developer ID de Apple y notarizado por Apple, así que tu Mac puede comprobar "
            "que es la app que hicimos y que nadie la ha modificado.",
            "lyn-host solo atiende a tu propio Lyn: el mismo usuario del Mac y un proceso que macOS confirma que está "
            "firmado por el desarrollador de Lyn con el identificador de paquete de Lyn. Ningún otro programa puede "
            "abrir shells a través de él.",
            "Una actualización solo se instala si está firmada por el desarrollador de Lyn y Gatekeeper la acepta.",
            "macOS te pregunta antes de que los programas de Lyn accedan a carpetas protegidas, a la cámara, al "
            "micrófono o a otras apps, y tú decides.",
            f"Si encuentras un problema de seguridad, escribe a {M}.",
        ]),
        ("Descargas", [
            "Lyn se descarga de GitHub, directamente o a través de Homebrew, con sus propias condiciones. GitHub "
            "cuenta cuántas veces se descarga un archivo de una versión, sin decirnos quién lo descargó.",
        ]),
        ("Este sitio web", [
            "Este sitio web no usa cookies y no tiene estadísticas ni seguimiento. Lo sirve Cloudflare.",
        ]),
        ("Contacto", [f"Si tienes preguntas sobre privacidad, escribe a {M}."]),
    ],
    "support_seo_title": "Soporte de Lyn – ayuda con el terminal Mac de código abierto",
    "support_seo_description": "Ayuda con Lyn para Mac: acceso a carpetas, bash, iconos de programas, notificaciones "
                               "de Claude Code, fuentes, la tecla Opción y dónde guarda Lyn sus archivos.",
    "support_title": "Soporte",
    "support_lead": f'Lyn es de código abierto, así que lo mejor es plantear las preguntas y los errores como '
                    f'incidencias en <a href="{REPO}/issues">GitHub</a>, donde otros también pueden encontrar la '
                    f'respuesta. También puedes escribir a {M}.',
    "contact_issues": "Errores, preguntas e ideas",
    "contact_mail": "Lo que prefieras no publicar",
    "support_faq": [
        ("macOS pregunta si Lyn puede abrir una carpeta", [
            "Los programas que ejecutas en Lyn piden acceso a las carpetas protegidas a través de Lyn, por eso macOS "
            "nombra a Lyn. Elige Permitir para las carpetas en las que trabajas. Puedes cambiarlo más tarde en "
            "Ajustes del Sistema › Privacidad y seguridad › Archivos y carpetas."]),
        ("El registro de comandos en bash", [
            "zsh no necesita configuración y fish 4 funciona por sí solo. Para bash, añade esta línea a ~/.bashrc:",
            "<code>[[ $TERM_PROGRAM == Lyn ]] &amp;&amp; source \"$HOME/Library/Application Support/Lyn/shell/lyn.bash\"</code>"]),
        ("Dar un icono a un programa", [
            "Lyn usa el icono de la app en la que vive un programa, o el de una app instalada con el nombre del "
            "programa. Para todo lo demás, pon un PNG con el nombre del programa (por ejemplo <code>htop.png</code>) "
            "en ~/Library/Application Support/Lyn/icons. Aparece cuando reinicias Lyn."]),
        ("Notificaciones de Claude Code", [
            "En Claude Code, elige /config › notifications › iTerm2 (OSC 9). A partir de ahí, Lyn muestra una "
            "notificación de macOS cuando Claude te necesita en un panel que no estás mirando, y al hacer clic en "
            "ella te lleva allí."]),
        ("Cambiar la fuente", [
            "Añade <code>font_family = \"JetBrains Mono\"</code> (o cualquier familia instalada) a "
            "~/Library/Application Support/Lyn/config.toml. Lyn usa Menlo cuando no encuentra la fuente. El tamaño "
            "del texto se cambia con ⌘+ y ⌘−."]),
        ("La tecla Opción como Meta", [
            "Abre Ajustes (⌘,) y activa «Usar Opción como Alt» en Teclado si usas atajos con Meta en Emacs o en tu shell."]),
        ("¿Dónde están mis shells?", [
            "Después de cerrar Lyn, su ayudante conserva tus shells durante 10 minutos. Abre Lyn en ese tiempo y "
            "cada panel vuelve tal como estaba; pasado ese tiempo, los paneles empiezan de cero en sus carpetas "
            "guardadas."]),
    ],
    "notfound_title": "Página no encontrada",
    "notfound_text": "La página que buscas se ha movido o nunca existió.",
    "notfound_home": "Ir a la página principal",
}
