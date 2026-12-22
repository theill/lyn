# Spanish website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come from build_website.
T = {
    "lang": "es", "locale": "es_ES", "prefix": "/es/",
    "title": "Lyn – terminal tranquilo y rápido de código abierto para Mac",
    "description": "Lyn es un terminal gratis y de código abierto para macOS, en Rust: iconos reales en pestañas "
                   "y paneles, shells que sobreviven al reinicio y sin telemetría.",
    "og_tagline": "Un terminal tranquilo y rápido para Mac.",
    "og_lines": ["Un terminal tranquilo", "y rápido para Mac."],
    "nav": [("#funciones", "Funciones"), ("#privacidad", "Privacidad"), ("#preguntas", "Preguntas")],
    "support": "Soporte", "privacy": "Privacidad", "nav_label": "Menú principal", "lang_label": "Idioma",
    "github": "GitHub",
    "eyebrow": "Para Mac · Código abierto",
    "promise": "Un terminal tranquilo y rápido.",
    "lead": "Lyn mantiene la ventana en calma y pone delante lo que se ejecuta en ella. Cada pestaña y cada panel "
            "muestran el icono real de su programa, tus shells siguen funcionando cuando cierras Lyn y nada sale de "
            "tu Mac. Lyn significa «relámpago» en danés.",
    "download": "Descargar para Mac", "download_sub": "Gratis · versión {version}",
    "source": "Ver el código fuente", "source_sub": "Licencia MIT, en GitHub",
    "or_brew": "O con Homebrew",
    "copy": "Copiar", "copied": "Copiado",
    "requirements": "macOS 12 o posterior · Apple Silicon e Intel · firmado y notarizado por Apple",
    "shot_alt": {
        "hero-light": "Lyn con tres pestañas en una barra redondeada y tres paneles: un git log, vim con su propio "
                      "fondo oscuro y una ejecución de pruebas",
        "hero-dark": "La misma ventana de Lyn con el aspecto oscuro",
        "agents": "Claude Code en un panel, con el icono de Claude en la pestaña y en la cabecera del panel; una "
                  "imagen en línea y emoji en color en el otro",
        "quit": "Lyn pregunta «¿Salir de Lyn?»: aún hay un comando en marcha, y Lyn conserva tus shells diez minutos "
                "después de cerrarse",
    },
    "icons_kicker": "Pestañas y paneles",
    "icons_title": "Mira qué se ejecuta y dónde.",
    "icons_text": "Cada pestaña lleva el nombre de lo que se ejecuta en ella y el icono de ese programa. Ejecuta "
                  "claude y verás el de Claude; una pestaña con tres paneles despliega tres tarjetas pequeñas, una "
                  "por panel.",
    "icons_points": ["Los iconos salen de la app del programa, o de un PNG que dejas en la carpeta de iconos de Lyn",
                     "Cada panel es una tarjeta redondeada con una cabecera para dividirlo, ampliarlo y cerrarlo",
                     "Los paneles sin foco se ven atenuados, así que destaca aquel en el que escribes",
                     "Las divisiones se reparten por igual hasta que arrastras tú un separador, con hasta 32 paneles "
                     "por pestaña"],
    "survive_kicker": "Las shells sobreviven",
    "survive_title": "Cierra. Vuelve a abrir. Sigue en marcha.",
    "survive_text": "Un pequeño ayudante mantiene tus shells en marcha cuando Lyn se cierra, falla o se actualiza. "
                    "Abre Lyn de nuevo y cada panel vuelve con su salida: vim, tu servidor de desarrollo y el agente "
                    "que dejaste a media frase están donde estaban.",
    "survive_points": ["Pestañas, nombres, colores, divisiones y carpetas vuelven solos",
                       "Se vuelven a mostrar los últimos 4 MB de salida de cada shell",
                       "Actualizar Lyn lo reinicia sin cerrar ni una sola shell",
                       "Guarda una ventana como archivo de espacio de trabajo y añádelo al repositorio de tu proyecto"],
    "fast_kicker": "Rápido, y medido",
    "fast_title": "Escrito en Rust, dibujado con Metal.",
    "fast_text": "Lyn lee tu shell en su propio hilo, pinta solo lo que ha cambiado y responde a las preguntas de un "
                 "programa desde el mismo hilo que las leyó. Con Lyn, Ghostty y Rex turnándose en el mismo Mac, "
                 "estas son las medianas.",
    "stats": [("27 µs", "para responder a una pregunta que un programa hace al terminal. Ghostty tardó 44 µs y Rex "
                        "47 µs."),
              ("141 ms", "desde que se abre hasta tener una shell lista para escribir."),
              ("Empate", "al imprimir 20.000 líneas: los tres a menos de 3 ms entre sí.")],
    "fast_link": "Cómo se midió, con los datos en bruto",
    "look_kicker": "Claro y oscuro",
    "look_title": "Los programas ponen el color.",
    "look_text": "Lyn sigue a tu Mac entre el modo claro y el oscuro, o se queda en el que elijas. Un programa a "
                 "pantalla completa que pinta su propio fondo, como vim con un esquema de colores oscuro, llena con "
                 "él toda su tarjeta, cabecera incluida.",
    "look_points": ["San Francisco para la interfaz, Menlo o la fuente que indiques para el terminal",
                    "Seis colores discretos para marcar una pestaña, y nada más que llame la atención",
                    "Una ventana de ajustes nativa y una barra de menús nativa con todos los comandos"],
    "keys_kicker": "Primero, el teclado",
    "keys_title": "Todo está a un atajo de distancia.",
    "keys": [(["⌘", "T"], "Nueva pestaña"), (["⌘", "D"], "Dividir a la derecha"), (["⌘", "⇧", "D"], "Dividir abajo"),
             (["⌘", "⇧", "↩"], "Ampliar un panel"), (["⌘", "P"], "Paleta de comandos"),
             (["⌘", "F"], "Buscar en el historial"), (["⌘", "G"], "Panel de Git"),
             (["⌘", "⇧", "H"], "Registro de comandos")],
    "more_kicker": "Y además",
    "more_title": "Lo que un terminal debería hacer sin más.",
    "more_points": ["Imágenes en línea y emoji en color, banderas y 👩‍💻 incluidos",
                    "El protocolo de teclado de Kitty, para que Mayúsculas-Retorno llegue a Claude Code",
                    "Un registro de comandos con el resultado de cada comando y cuánto tardó",
                    "Una notificación cuando termina un comando largo en un panel que no ves",
                    "Una búsqueda que encuentra coincidencias en líneas partidas y en todo el historial",
                    "Más de una ventana; mueve una pestaña a una nueva, con sus shells",
                    "Suelta archivos en la ventana para escribir sus rutas",
                    "Los comandos se ponen en verde mientras los escribes, en cuanto zsh puede ejecutarlos",
                    "Bracketed paste, con una vista previa antes de pegar varias líneas"],
    "private_kicker": "Privacidad",
    "private_title": "Sin cuenta. Sin telemetría. Sin red.",
    "private_text": "Lyn no hace peticiones de red por su cuenta. Pregunta a GitHub si hay una versión nueva cuando "
                    "eliges Buscar actualizaciones, y en ningún otro momento, salvo que le permitas descargar iconos de "
                    "los sitios web de tus proyectos. Lo que escribes y lo que imprimen tus programas queda entre tú y "
                    "ellos.",
    "private_facts": ["Sin cuenta, sin estadísticas, sin vistas web",
                      "El registro de comandos vive en memoria y desaparece al cerrar el panel",
                      "El ayudante de shells solo responde a un Lyn firmado por el desarrollador de Lyn",
                      "Las actualizaciones se comprueban con la firma de Lyn y con Gatekeeper antes de instalarse"],
    "private_link": "Leer la política de privacidad",
    "price_title": "Un terminal, no una suscripción.",
    "price_lines": ["Lyn es gratis y de código abierto.",
                    "Sin cuenta, sin versión de pago, nada guardado para más adelante. El código está en GitHub con "
                    "licencia MIT, y todo lo que hay en él es lo que se ejecuta en tu Mac."],
    "selfware_title": "Hecho para una persona. Tuyo para desmontarlo.",
    "selfware_text": "Lyn empezó como el terminal de Peter, hecho a la medida de su forma de trabajar, y ya era su "
                     "terminal de cada día dos horas después de la primera línea. Él lo llama selfware: software "
                     "hecho para uno mismo. Es de código abierto para que puedas construir el tuyo a partir de él: "
                     "las incidencias y las pull requests son bienvenidas, y un fork también.",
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
    "cta_title": "Tranquilo, rápido, tuyo.",
    "cta_text": "Gratis · Código abierto · Nada sale de tu Mac.",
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
