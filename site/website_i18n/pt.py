# Brazilian Portuguese website text for site/build_website.py (same keys as TEXT["en"]); served at /pt/ with html lang pt-BR. SUPPORT_MAIL, M, ISSUES and REPO come from build_website.
T = {
    "lang": "pt", "locale": "pt_BR", "prefix": "/pt/",
    "title": "Lyn – terminal tranquilo, rápido e de código aberto para Mac",
    "description": "O Lyn é um terminal grátis e de código aberto para macOS, em Rust: ícones reais em abas "
                   "e painéis, shells que sobrevivem a reinícios, sem conta nem telemetria.",
    "og_tagline": "Um terminal tranquilo e rápido para Mac.",
    "nav": [("#recursos", "Recursos"), ("#privacidade", "Privacidade"), ("#perguntas", "Perguntas")],
    "support": "Suporte", "privacy": "Privacidade", "nav_label": "Menu principal", "lang_label": "Idioma",
    "github": "GitHub",
    "field": {
        "title_lines": ["Relâmpago", "sem trovão."],
        "lead": "O Lyn é um terminal para Mac. Ele responde em 27 microssegundos, mantém seus shells rodando "
                "quando é encerrado e não faz barulho com nenhuma das duas coisas.",
        "download": "Baixar para Mac",
        "brew": "Copiar comando do Homebrew",
        "brew_done": "Comando copiado",
        "quit": "Encerrar Lyn",
        "open": "Abrir Lyn",
        "closed": "O Lyn foi encerrado. Os três shells continuam rodando, e o servidor de desenvolvimento "
                  "segue respondendo.",
        "closed_one": "O Lyn foi encerrado. Os três shells continuam rodando, e o servidor de desenvolvimento"
                      " respondeu a mais 1 requisição.",
        "closed_many": "O Lyn foi encerrado. Os três shells continuam rodando, e o servidor de "
                       "desenvolvimento respondeu a mais {n} requisições.",
        "word": "Os dinamarqueses têm uma palavra para este céu. Kornmod são os relâmpagos de verão distantes"
                " demais para se ouvir, sobre a cevada, no fim de agosto. Lyn é a palavra para o próprio "
                "relâmpago.",
        "survive_title": "Encerre. Reabra. Ainda rodando.",
        "survive": ["Um pequeno auxiliar mantém seus shells vivos quando o Lyn é encerrado, trava ou é "
                    "atualizado. Abra o Lyn de novo em até dez minutos e cada painel volta com a sua saída: o"
                    " vim, o servidor de desenvolvimento, o agente que você deixou no meio da frase.",
                    "Abas, nomes, cores, divisões e pastas também voltam. Salve uma janela como arquivo de "
                    "espaço de trabalho e faça commit dele com seu projeto."],
        "icons_title": "Veja o que roda onde",
        "icons_text": "Cada aba e cada painel levam o ícone do programa que roda ali. Divida uma aba e ela "
                      "abre em leque um cartão por painel. Estes são {shown} dos {total} ícones incluídos; no"
                      " prompt, o Lyn usa o do seu projeto.",
        "icons_label": "Digite um comando ou escolha um ícone",
        "fast_title": "Respondido antes de o som andar um centímetro",
        "fast_text": "Os programas fazem perguntas ao terminal o dia todo: onde está o cursor, que cor é "
                     "esta. O Lyn responde em 27 microssegundos. Nesse tempo, o trovão percorre 9 milímetros."
                     " Veja até onde ele chega enquanto cada terminal pensa.",
        "fast_chart": "Distância que o som percorre antes de cada terminal responder",
        "fast_bars": [("Lyn, 27 µs", "9 mm"), ("Ghostty, 44 µs", "15 mm"), ("Rex, 47 µs", "16 mm")],
        "fast_notes": ["Da abertura até um shell pronto para você digitar são 141 milissegundos.",
                       "Ao imprimir 20.000 linhas, dá empate. Os três terminam a menos de 3 milissegundos um "
                       "do outro.",
                       "Medianas, com os três se revezando no mesmo Mac."],
        "fast_link": "Como foi medido, com os números brutos",
        "look_title": ["Escuro ao anoitecer,", "claro pela manhã"],
        "look_text": "O Lyn acompanha seu Mac entre claro e escuro, ou fica no que você escolher.",
        "look_drag": "Arraste sobre o campo.",
        "look_label": "Comparar as aparências escura e clara",
        "look_light": "O Lyn com três abas em uma faixa arredondada e três painéis: um git log, o vim com seu"
                      " próprio fundo escuro e uma execução de testes",
        "look_dark": "A mesma janela do Lyn na aparência escura",
        "sync_title": "Digite uma vez, rode em todos os painéis",
        "sync_text": "Pressione ⌘⇧I e o que você digita vai para todos os painéis da aba, até você pressionar"
                     " de novo. Experimente: clique em um painel e digite.",
        "synced": "Sinc.",
        "sync_label": "Comando para {folder}",
        "more": [("Peça uma segunda opinião",
                  "⌘⇧E pega a resposta de um painel e a leva ao agente de outro, perguntando se está certa."),
                 ("Pegue um painel e mude-o de lugar",
                  "Arraste um painel pelo cabeçalho para trocá-lo com outro, encaixá-lo em um lado ou dar a "
                  "ele uma coluna inteira.")],
        "just_title": "O que um terminal deveria simplesmente fazer",
        "just": ["Imagens embutidas e emoji coloridos, bandeiras e 👩‍💻 incluídos",
                 "O protocolo de teclado do Kitty, para que Shift-Return chegue ao Claude Code",
                 "Um registro de comandos com o resultado de cada comando e quanto tempo ele levou",
                 "Uma notificação quando um comando longo termina em um painel que você não está vendo",
                 "Busca que encontra resultados em linhas quebradas e em todo o histórico",
                 "Os comandos ficam verdes enquanto você digita, assim que o zsh consegue executá-los",
                 "Bracketed paste, com uma prévia antes de colar várias linhas",
                 "Doze idiomas, entre eles o português"],
        "keys_title": "Tudo pelo teclado",
        "keys": [("⌘ T", "Nova aba"),
                 ("⌘ D", "Dividir à direita"),
                 ("⌘ ⇧ D", "Dividir abaixo"),
                 ("⌘ ⇧ ↩", "Ampliar um painel"),
                 ("⌘ P", "Paleta de comandos"),
                 ("⌘ F", "Buscar no histórico"),
                 ("⌘ G", "Painel do Git"),
                 ("⌘ ⇧ H", "Registro de comandos")],
        "private_title": ["Nada sai", "do seu Mac"],
        "private": ["Não há conta, telemetria nem visualização web. O Lyn fica on-line quando você busca "
                    "atualizações e, fora isso, só se você permitir que ele baixe ícones dos sites dos seus "
                    "projetos.",
                    "O Lyn é grátis, com licença MIT e sem versão paga. Peter Theill o criou na Dinamarca "
                    "como seu próprio terminal, e o código está lá para você fazer o seu."],
        "private_link": "Ler a política de privacidade",
        "end_title": ["Tranquilo, rápido,", "seu"],
        "end_note": "Versão {version}, grátis, para macOS 12 ou posterior",
    },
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
