# Brazilian Portuguese website text for site/build_website.py (same keys as TEXT["en"]); served at /pt/ with html lang pt-BR. SUPPORT_MAIL, M, ISSUES and REPO come from build_website.
T = {
    "lang": "pt", "locale": "pt_BR", "prefix": "/pt/",
    "title": "Lyn – terminal tranquilo, rápido e de código aberto para Mac",
    "description": "O Lyn é um terminal grátis e de código aberto para macOS, em Rust: ícones reais em abas "
                   "e painéis, shells que sobrevivem a reinícios, sem conta nem telemetria.",
    "og_tagline": "Um terminal tranquilo e rápido para Mac.",
    "og_lines": ["Um terminal tranquilo", "e rápido para Mac."],
    "nav": [("#recursos", "Recursos"), ("#privacidade", "Privacidade"), ("#perguntas", "Perguntas")],
    "support": "Suporte", "privacy": "Privacidade", "nav_label": "Menu principal", "lang_label": "Idioma",
    "github": "GitHub",
    "eyebrow": "Para Mac · Código aberto",
    "promise": "Um terminal tranquilo e rápido.",
    "lead": "O Lyn mantém a janela calma e coloca em primeiro lugar o que roda nela. Cada aba e cada painel mostram o "
            "ícone real do seu programa, seus shells continuam rodando quando você encerra o Lyn e nada sai do seu "
            "Mac. Lyn quer dizer “relâmpago” em dinamarquês.",
    "download": "Baixar para Mac", "download_sub": "Grátis · versão {version}",
    "source": "Ver o código-fonte", "source_sub": "Licença MIT, no GitHub",
    "or_brew": "Ou com o Homebrew",
    "copy": "Copiar", "copied": "Copiado",
    "requirements": "macOS 12 ou posterior · Apple Silicon e Intel · assinado e notarizado pela Apple",
    "shot_alt": {
        "hero-light": "O Lyn com três abas em uma faixa arredondada e três painéis: um git log, o vim com seu próprio "
                      "fundo escuro e uma execução de testes",
        "hero-dark": "A mesma janela do Lyn na aparência escura",
        "agents": "O Claude Code em um painel, com o ícone do Claude na aba e no cabeçalho do painel; uma imagem "
                  "embutida e emoji coloridos no outro",
        "quit": "O Lyn perguntando “Encerrar o Lyn?”: um comando ainda está rodando, e o Lyn guarda seus shells por dez "
                "minutos depois de encerrado",
    },
    "icons_kicker": "Abas e painéis",
    "icons_title": "Veja o que roda onde.",
    "icons_text": "Cada aba leva o nome do que roda nela e o ícone desse programa. Rode claude e você vê o do Claude; "
                  "uma aba com três painéis abre em leque três cartões pequenos, um por painel.",
    "icons_points": ["Os ícones vêm do app do programa, ou de um PNG que você coloca na pasta de ícones do Lyn",
                     "Cada painel é um cartão arredondado com um cabeçalho para dividir, ampliar e fechar",
                     "Painéis sem foco ficam esmaecidos, então aquele em que você digita se destaca",
                     "As divisões ficam iguais até você mesmo arrastar um divisor, com até 32 painéis por aba"],
    "survive_kicker": "Shells que sobrevivem",
    "survive_title": "Encerre. Reabra. Ainda rodando.",
    "survive_text": "Um pequeno auxiliar mantém seus shells rodando quando o Lyn é encerrado, trava ou é atualizado. "
                    "Abra o Lyn de novo e cada painel volta com a sua saída: o vim, seu servidor de desenvolvimento e "
                    "o agente que você deixou no meio da frase estão onde estavam.",
    "survive_points": ["Abas, nomes, cores, divisões e pastas voltam sozinhos",
                       "Os últimos 4 MB de saída de cada shell aparecem de novo",
                       "Atualizar o Lyn o reinicia sem encerrar nenhum shell",
                       "Salve uma janela como arquivo de espaço de trabalho e faça commit dele com seu projeto"],
    "fast_kicker": "Rápido, e medido",
    "fast_title": "Escrito em Rust, desenhado com Metal.",
    "fast_text": "O Lyn lê seu shell em uma thread própria, redesenha só o que mudou e responde às perguntas de um "
                 "programa na mesma thread que as leu. Com o Lyn, o Ghostty e o Rex se revezando no mesmo Mac, estas "
                 "são as medianas.",
    "stats": [("27 µs", "para responder a uma pergunta que um programa faz ao terminal. O Ghostty levou 44 µs, o Rex "
                        "47 µs."),
              ("141 ms", "da abertura até um shell pronto para você digitar."),
              ("Empate", "ao imprimir 20.000 linhas: os três a menos de 3 ms um do outro.")],
    "fast_link": "Como foi medido, com os números brutos",
    "look_kicker": "Claro e escuro",
    "look_title": "Os programas definem a cor.",
    "look_text": "O Lyn acompanha seu Mac entre claro e escuro, ou fica no que você escolher. Um programa em tela cheia "
                 "que pinta o próprio fundo, como o vim com um esquema de cores escuro, preenche com ele todo o seu "
                 "cartão, cabeçalho incluído.",
    "look_points": ["San Francisco na interface, Menlo ou qualquer fonte que você indicar no terminal",
                    "Seis cores discretas para marcar uma aba, e nada mais que grite",
                    "Uma janela de ajustes nativa e uma barra de menus nativa com todos os comandos"],
    "keys_kicker": "Teclado primeiro",
    "keys_title": "Tudo a um atalho de distância.",
    "keys": [(["⌘", "T"], "Nova aba"), (["⌘", "D"], "Dividir à direita"), (["⌘", "⇧", "D"], "Dividir abaixo"),
             (["⌘", "⇧", "↩"], "Ampliar um painel"), (["⌘", "P"], "Paleta de comandos"),
             (["⌘", "F"], "Buscar no histórico"), (["⌘", "G"], "Painel do Git"),
             (["⌘", "⇧", "H"], "Registro de comandos")],
    "more_kicker": "Também tem",
    "more_title": "O que um terminal deveria simplesmente fazer.",
    "more_points": ["Imagens embutidas e emoji coloridos, bandeiras e 👩‍💻 incluídos",
                    "O protocolo de teclado do Kitty, para que Shift-Return chegue ao Claude Code",
                    "Um registro de comandos com o resultado de cada comando e quanto tempo ele levou",
                    "Uma notificação quando um comando longo termina em um painel que você não está vendo",
                    "Busca que encontra resultados em linhas quebradas e em todo o histórico",
                    "Mais de uma janela; mova uma aba para uma nova, com shells e tudo",
                    "Solte arquivos na janela para digitar os caminhos deles",
                    "Os comandos ficam verdes enquanto você digita, assim que o zsh consegue executá-los",
                    "Bracketed paste, com uma prévia antes de colar várias linhas"],
    "private_kicker": "Privacidade",
    "private_title": "Sem conta. Sem telemetria. Sem rede.",
    "private_text": "O Lyn não faz requisições de rede por conta própria. Ele pergunta ao GitHub por uma versão mais nova"
                    " quando você escolhe Buscar Atualizações, e em nenhum outro momento, a menos que você permita baixar"
                    " ícones dos sites dos seus projetos. O que você digita e o que seus programas imprimem fica entre "
                    "você e eles.",
    "private_facts": ["Sem conta, sem estatísticas, sem web views",
                      "O registro de comandos fica na memória e some quando o painel é fechado",
                      "O auxiliar de shells só atende um Lyn assinado pelo desenvolvedor do Lyn",
                      "As atualizações são verificadas com a assinatura do Lyn e com o Gatekeeper antes de serem "
                      "instaladas"],
    "private_link": "Ler a política de privacidade",
    "price_title": "Um terminal, não uma assinatura.",
    "price_lines": ["O Lyn é grátis e de código aberto.",
                    "Sem conta, sem versão paga, nada guardado para depois. O código está no GitHub com licença MIT, "
                    "e tudo o que está nele é o que roda no seu Mac."],
    "selfware_title": "Feito para uma pessoa. Seu para desmontar.",
    "selfware_text": "O Lyn começou como o terminal do próprio Peter, moldado ao jeito como ele trabalha, e já era o "
                     "terminal dele no dia a dia duas horas depois da primeira linha. Ele chama isso de selfware: "
                     "software feito para si mesmo. É de código aberto para que você possa construir o seu a partir "
                     "dele: issues e pull requests são bem-vindos, e um fork também.",
    "faq_title": "Perguntas e respostas",
    "faq": [
        ("Quanto custa o Lyn?", "Nada. O Lyn é grátis e de código aberto sob a licença MIT, sem conta e sem versão "
                                "paga."),
        ("Em quais Macs ele roda?", "macOS 12 Monterey ou posterior, em Apple Silicon e Intel. O app é assinado com "
                                    "Developer ID e notarizado pela Apple, então abre sem aviso."),
        ("Como mantenho o Lyn atualizado?", "Escolha Lyn › Buscar Atualizações…. Com o seu OK, o Lyn baixa a nova "
                                            "versão, verifica a assinatura, faz a troca e reinicia, e seus shells "
                                            "continuam rodando. Com o Homebrew, brew upgrade --cask lyn faz o mesmo."),
        ("Minha configuração de shell continua funcionando?", "Sim. O Lyn inicia seu shell de login com a sua própria "
                                                              "configuração e não a altera. O zsh ganha o registro de "
                                                              "comandos e a coloração de comandos sem configurar nada, "
                                                              "o fish 4 funciona sozinho e o bash precisa de uma linha "
                                                              "no .bashrc (veja Suporte)."),
        ("Funciona com o Claude Code?", "Sim. O Claude Code ganha seu próprio ícone na aba e no painel, Shift-Return "
                                        "funciona pelo protocolo de teclado do Kitty e o Lyn transforma os pedidos de "
                                        "atenção do Claude em notificações do macOS."),
        ("O que está faltando?", "O Lyn está na versão 0.5 e se comporta como tal. Gráficos do Kitty e imagens Sixel "
                                 "ainda não existem, e a escrita da direita para a esquerda e outros sistemas de "
                                 "escrita complexos ainda precisam de trabalho."),
        ("Quem faz o Lyn?", "Peter Theill, na Dinamarca, como o terminal que ele mesmo usa todo dia. O Lyn faz parte "
                            "do Lokal, apps pequenos que mantêm seus dados no seu dispositivo."),
    ],
    "faq_more": f'Outra dúvida? Veja <a href="/support">Suporte</a> ou abra uma issue no <a href="{REPO}/issues">GitHub</a>.',
    "cta_title": "Tranquilo, rápido, seu.",
    "cta_text": "Grátis · Código aberto · Nada sai do seu Mac.",
    "footer_tagline": "Um terminal tranquilo e rápido para Mac.",
    "privacy_seo_title": "Privacidade do Lyn – sem conta, sem telemetria, sem rede",
    "privacy_seo_description": "O Lyn não coleta nada: sem conta, sem estatísticas e sem requisições de rede além das que você pede."
                               " Tudo fica no seu Mac.",
    "privacy_title": "Política de privacidade",
    "privacy_lead": "Em resumo: o Lyn não coleta nada sobre você. Ele não tem conta, telemetria nem servidor próprio.",
    "privacy_body": [
        ("O que o Lyn envia pela rede", [
            "Nada por conta própria. Quando você escolhe Lyn › Buscar Atualizações…, o Lyn pergunta ao GitHub "
            "pela versão mais recente e, com o seu OK, baixa a versão do GitHub. Se você não ativar a opção "
            "abaixo, essa é a única conexão que o Lyn faz, e a <a "
            "href=\"https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement\">declaração"
            " de privacidade</a> do GitHub se aplica a ela.",
            "“Ícones dos sites dos projetos” (Ajustes › Geral) fica desativado até você ativar. Quando está "
            "ativado e você abre a pasta de um projeto sem ícone, o Lyn baixa um do site indicado nos arquivos do"
            " projeto e guarda uma cópia no seu Mac. Esse site vê o seu endereço IP, como em qualquer visita. "
            "Quando você executa um servidor de desenvolvimento, o Lyn pode pedir o ícone a ele; essa requisição "
            "não sai do seu Mac.",
            "Os programas que você roda no Lyn fazem as próprias conexões. O Lyn não as vê, não as registra nem as "
            "repassa; ele só desenha o texto que eles imprimem.",
        ]),
        ("O que fica no seu Mac", [
            "Seus ajustes, o espaço de trabalho salvo (abas, nomes, cores, divisões e pastas), os arquivos de "
            "integração de shell do Lyn e os ícones de programa que você adicionar ficam em "
            "~/Library/Application Support/Lyn.",
            "O registro de comandos e a saída que ele captura ficam só na memória, por painel, e somem quando o painel "
            "é fechado ou o Lyn é encerrado.",
            "O auxiliar de shells, lyn-host, guarda na memória os últimos 4 MB de saída de cada shell para que o Lyn "
            "possa mostrá-los de novo ao ser reaberto. Um shell ao qual ninguém se reconecta em 10 minutos é "
            "encerrado, e a saída dele junto.",
            "Seu shell pode manter o próprio histórico, como em qualquer terminal.",
        ]),
        ("Como o Lyn é protegido", [
            "O Lyn é assinado com um Developer ID da Apple e notarizado pela Apple, então seu Mac pode verificar que "
            "ele é o app que fizemos e que ninguém o alterou.",
            "O lyn-host só atende o seu próprio Lyn: o mesmo usuário no Mac e um processo que o macOS confirma estar "
            "assinado pelo desenvolvedor do Lyn com o identificador de pacote do Lyn. Nenhum outro programa pode abrir "
            "shells por meio dele.",
            "Uma atualização só é instalada se estiver assinada pelo desenvolvedor do Lyn e for aceita pelo "
            "Gatekeeper.",
            "O macOS pergunta a você antes que programas no Lyn acessem pastas protegidas, a câmera, o microfone ou "
            "outros apps, e você decide.",
            f"Se você encontrar um problema de segurança, escreva para {M}.",
        ]),
        ("Downloads", [
            "O Lyn é baixado do GitHub, diretamente ou pelo Homebrew, sob os termos deles. O GitHub conta quantas "
            "vezes um arquivo de versão é baixado, sem nos dizer quem o baixou.",
        ]),
        ("Este site", [
            "Este site não usa cookies e não tem estatísticas nem rastreamento. Ele é servido pela Cloudflare.",
        ]),
        ("Contato", [f"Dúvidas sobre privacidade podem ser enviadas para {M}."]),
    ],
    "support_seo_title": "Suporte do Lyn – ajuda com o terminal Mac de código aberto",
    "support_seo_description": "Ajuda com o Lyn para Mac: acesso a pastas, bash, ícones de programas, notificações "
                               "do Claude Code, fontes, a tecla Option e onde o Lyn guarda seus arquivos.",
    "support_title": "Suporte",
    "support_lead": f'O Lyn é de código aberto, então o melhor lugar para dúvidas e bugs são as issues no '
                    f'<a href="{REPO}/issues">GitHub</a>, onde outras pessoas também encontram a resposta. Você também '
                    f'pode escrever para {M}.',
    "contact_issues": "Bugs, dúvidas e ideias",
    "contact_mail": "O que você prefere não publicar",
    "support_faq": [
        ("O macOS pergunta se o Lyn pode abrir uma pasta", [
            "Programas que você roda no Lyn pedem acesso a pastas protegidas por meio do Lyn, por isso o macOS cita o "
            "Lyn. Escolha Permitir para as pastas em que você trabalha. Você pode mudar isso depois em Ajustes do "
            "Sistema › Privacidade e Segurança › Arquivos e Pastas."]),
        ("O registro de comandos no bash", [
            "O zsh não precisa de configuração e o fish 4 funciona sozinho. Para o bash, adicione esta linha ao "
            "~/.bashrc:",
            "<code>[[ $TERM_PROGRAM == Lyn ]] &amp;&amp; source \"$HOME/Library/Application Support/Lyn/shell/lyn.bash\"</code>"]),
        ("Dar um ícone a um programa", [
            "O Lyn usa o ícone do app em que um programa está, ou de um app instalado com o nome do programa. Para o "
            "resto, coloque um PNG com o nome do programa (por exemplo, <code>htop.png</code>) em "
            "~/Library/Application Support/Lyn/icons. Ele aparece depois que você reinicia o Lyn."]),
        ("Notificações do Claude Code", [
            "No Claude Code, escolha /config › notifications › iTerm2 (OSC 9). A partir daí, o Lyn mostra uma "
            "notificação do macOS quando o Claude precisa de você em um painel que você não está olhando, e um clique "
            "nela leva você até lá."]),
        ("Mudar a fonte", [
            "Adicione <code>font_family = \"JetBrains Mono\"</code> (ou qualquer família instalada) a "
            "~/Library/Application Support/Lyn/config.toml. O Lyn usa a Menlo quando não encontra a fonte. O tamanho "
            "do texto muda com ⌘+ e ⌘−."]),
        ("A tecla Option como Meta", [
            "Abra Ajustes (⌘,) e ative “Usar Option como Alt” em Teclado se você usa atalhos com Meta no Emacs ou no seu "
            "shell."]),
        ("Para onde foram meus shells?", [
            "Depois que o Lyn é encerrado, o auxiliar dele mantém seus shells por 10 minutos. Abra o Lyn nesse tempo e "
            "cada painel volta como estava; depois disso, os painéis começam do zero nas pastas salvas."]),
    ],
    "notfound_title": "Página não encontrada",
    "notfound_text": "A página que você procura mudou de lugar ou nunca existiu.",
    "notfound_home": "Ir para a página inicial",
}
