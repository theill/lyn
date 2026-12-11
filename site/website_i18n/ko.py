# Korean website text for site/build_website.py (same keys as TEXT["en"]). SUPPORT_MAIL, M, ISSUES and REPO come from build_website.
T = {
    "lang": "ko", "locale": "ko_KR", "prefix": "/ko/",
    "title": "Lyn – Mac용 조용하고 빠른 오픈 소스 터미널",
    "description": "Lyn은 Rust로 작성한 무료 오픈 소스 macOS 터미널입니다. 탭과 창마다 프로그램의 실제 아이콘이 보이고, "
                   "Lyn을 다시 시작해도 셸은 계속 실행되며, 계정도 텔레메트리도 없습니다.",
    "og_tagline": "Mac용 조용하고 빠른 터미널.",
    "og_lines": ["조용하고 빠른", "Mac용 터미널."],
    "nav": [("#features", "기능"), ("#privacy", "개인정보"), ("#faq", "자주 묻는 질문")],
    "support": "지원", "privacy": "개인정보 보호", "nav_label": "주 메뉴", "lang_label": "언어",
    "github": "GitHub",
    "eyebrow": "Mac용 · 오픈 소스",
    "promise": "조용하고 빠른 터미널.",
    "lead": "Lyn은 윈도우를 차분하게 유지하고, 그 안에서 실행되는 것을 앞에 둡니다. 모든 탭과 창에 그 프로그램의 실제 "
            "아이콘이 표시되고, Lyn을 종료해도 셸은 계속 실행되며, Mac 밖으로 나가는 것은 없습니다. Lyn은 덴마크어로 "
            "‘번개’라는 뜻입니다.",
    "download": "Mac용 다운로드", "download_sub": "무료 · 버전 {version}",
    "source": "소스 코드 보기", "source_sub": "MIT 라이선스, GitHub에 공개",
    "or_brew": "또는 Homebrew로",
    "copy": "복사", "copied": "복사됨",
    "requirements": "macOS 12 이상 · Apple Silicon 및 Intel · 서명 및 Apple 공증 완료",
    "shot_alt": {
        "hero-light": "둥근 트랙에 탭 세 개와 창 세 개가 있는 Lyn: git log, 자체 어두운 배경을 쓰는 vim, 테스트 실행",
        "hero-dark": "다크 모드로 본 같은 Lyn 윈도우",
        "agents": "한 창에서 실행 중인 Claude Code. 탭과 창 헤더에 Claude 아이콘이 보이고, 다른 창에는 인라인 이미지와 "
                  "컬러 이모지가 있습니다",
        "quit": "“Quit Lyn?”이라고 묻는 Lyn: 아직 실행 중인 명령이 있으며, Lyn은 종료 후 10분 동안 셸을 유지합니다",
    },
    "icons_kicker": "탭과 창",
    "icons_title": "어디서 무엇이 실행되는지 한눈에.",
    "icons_text": "각 탭에는 그 안에서 실행되는 것의 이름이 붙고, 그 프로그램의 아이콘이 함께 표시됩니다. claude를 실행하면 "
                  "Claude의 아이콘이 붙고, 창이 세 개인 탭에는 창마다 하나씩 작은 카드 세 장이 펼쳐집니다.",
    "icons_points": ["아이콘은 프로그램이 속한 앱에서 가져오거나, Lyn의 icons 폴더에 넣은 PNG를 씁니다",
                     "모든 창은 둥근 카드이며, 헤더에서 분할하고 확대하고 닫을 수 있습니다",
                     "포커스가 없는 창은 흐리게 보여, 지금 입력 중인 창이 눈에 띕니다",
                     "구분선을 직접 드래그하기 전까지 분할은 균등하게 유지되며, 탭 하나에 창을 32개까지 둘 수 있습니다"],
    "survive_kicker": "셸은 살아남습니다",
    "survive_title": "종료하고 다시 열어도, 여전히 실행 중.",
    "survive_text": "Lyn이 종료되거나, 충돌하거나, 업데이트되는 동안에도 작은 도우미가 셸을 계속 실행합니다. Lyn을 다시 "
                    "열면 모든 창이 출력과 함께 돌아옵니다. vim도, 개발 서버도, 말하던 도중에 두고 온 에이전트도 그 자리에 "
                    "있습니다.",
    "survive_points": ["탭, 이름, 색상, 분할, 폴더가 저절로 돌아옵니다",
                       "각 셸 출력의 마지막 4 MB를 다시 보여 줍니다",
                       "Lyn을 업데이트하면 다시 시작되지만, 셸은 하나도 종료되지 않습니다",
                       "윈도우를 워크스페이스 파일로 저장해 프로젝트와 함께 커밋할 수 있습니다"],
    "fast_kicker": "빠르고, 직접 측정했습니다",
    "fast_title": "Rust로 작성하고, Metal로 그립니다.",
    "fast_text": "Lyn은 셸을 전용 스레드에서 읽고, 바뀐 부분만 다시 그리며, 프로그램의 질의에는 그것을 읽은 스레드에서 "
                 "바로 답합니다. 같은 Mac에서 Lyn, Ghostty, Rex를 번갈아 실행했을 때의 중앙값은 다음과 같습니다.",
    "stats": [("27 µs", "프로그램이 터미널에 보낸 질의에 답하기까지. Ghostty는 44 µs, Rex는 47 µs가 걸렸습니다."),
              ("141 ms", "실행부터 입력할 준비가 된 셸이 뜨기까지."),
              ("동률", "20,000줄 출력: 세 터미널 모두 차이가 3 ms 이내였습니다.")],
    "fast_link": "측정 방법과 원본 수치 보기",
    "look_kicker": "라이트와 다크",
    "look_title": "색은 프로그램이 정합니다.",
    "look_text": "Lyn은 Mac에 맞춰 라이트와 다크를 오가거나, 직접 고른 쪽에 머뭅니다. 어두운 색 구성표를 쓰는 vim처럼 "
                 "직접 배경을 칠하는 전체 화면 프로그램은 헤더까지 포함해 카드 전체를 그 색으로 채웁니다.",
    "look_points": ["인터페이스에는 San Francisco, 터미널에는 Menlo 또는 원하는 글꼴",
                    "탭을 표시하는 차분한 색 여섯 가지, 그 밖에 튀는 것은 없습니다",
                    "네이티브 Settings와 모든 명령이 들어 있는 네이티브 메뉴 막대"],
    "keys_kicker": "키보드 우선",
    "keys_title": "모든 기능이 단축키 하나로.",
    "keys": [(["⌘", "T"], "새 탭"), (["⌘", "D"], "오른쪽으로 분할"), (["⌘", "⇧", "D"], "아래로 분할"),
             (["⌘", "⇧", "↩"], "창 확대"), (["⌘", "P"], "명령 팔레트"), (["⌘", "F"], "스크롤백 검색"),
             (["⌘", "G"], "Git 창"), (["⌘", "⇧", "H"], "명령 저널")],
    "more_kicker": "그 밖에도",
    "more_title": "터미널이라면 당연히 해야 할 일들.",
    "more_points": ["인라인 이미지와 컬러 이모지, 국기와 👩‍💻까지",
                    "Kitty 키보드 프로토콜을 지원해 Shift-Return이 Claude Code에 전달됩니다",
                    "명령마다 결과와 걸린 시간을 남기는 명령 저널",
                    "보이지 않는 창에서 오래 걸리는 명령이 끝나면 알림으로 알려 줍니다",
                    "줄바꿈된 줄을 넘어 스크롤백 전체에서 찾아 주는 검색",
                    "여러 윈도우를 지원하며, 탭을 셸째로 새 윈도우로 옮길 수 있습니다",
                    "윈도우에 파일을 끌어다 놓으면 경로가 입력됩니다",
                    "zsh가 실행할 수 있는 명령은 입력하는 동안 초록색으로 바뀝니다",
                    "브래킷 붙여넣기, 여러 줄을 붙여넣기 전에는 미리 보기를 보여 줍니다"],
    "private_kicker": "개인정보",
    "private_title": "계정 없음. 텔레메트리 없음. 네트워크 없음.",
    "private_text": "Lyn은 스스로 네트워크 요청을 보내지 않습니다. GitHub에 새 버전을 묻는 것은 Check for Updates를 "
                    "선택했을 때뿐입니다. 입력하는 내용과 프로그램이 출력하는 내용은 여러분과 프로그램 사이에만 머뭅니다.",
    "private_facts": ["계정, 분석, 웹 뷰 없음",
                      "명령 저널은 메모리에만 있고, 창을 닫으면 사라집니다",
                      "셸 도우미는 Lyn 개발자가 서명한 Lyn에만 응답합니다",
                      "업데이트는 설치 전에 Lyn의 서명과 Gatekeeper로 확인합니다"],
    "private_link": "개인정보 처리방침 읽기",
    "price_title": "구독이 아니라 터미널입니다.",
    "price_lines": ["Lyn은 무료이고, 오픈 소스입니다.",
                    "계정도, 유료 등급도, 나중을 위해 아껴 둔 기능도 없습니다. 코드는 MIT 라이선스로 GitHub에 공개되어 "
                    "있으며, 그 안에 있는 것이 Mac에서 실행되는 전부입니다."],
    "selfware_title": "한 사람을 위해 만들었습니다. 마음껏 뜯어보세요.",
    "selfware_text": "Lyn은 Peter가 자신의 작업 방식에 맞춰 만든 개인 터미널로, 첫 줄을 쓰고 두 시간 만에 매일 쓰는 "
                     "터미널이 되었습니다. 그는 이것을 셀프웨어(selfware)라고 부릅니다. 오픈 소스이니 이것을 바탕으로 "
                     "여러분만의 터미널을 만들 수 있습니다. 이슈와 풀 리퀘스트를 환영하며, 포크도 환영합니다.",
    "faq_title": "자주 묻는 질문",
    "faq": [
        ("Lyn은 얼마인가요?", "무료입니다. Lyn은 MIT 라이선스의 무료 오픈 소스이며, 계정도 유료 버전도 없습니다."),
        ("어떤 Mac에서 실행되나요?", "Apple Silicon과 Intel Mac의 macOS 12 Monterey 이상에서 실행됩니다. 앱은 Developer "
                                  "ID로 서명되고 Apple의 공증을 받았기 때문에 경고 없이 열립니다."),
        ("최신 상태로 유지하려면 어떻게 하나요?", "Lyn › Check for Updates…를 선택하세요. 확인을 누르면 Lyn이 새 버전을 "
                                             "내려받아 서명을 확인하고, 교체한 뒤 다시 시작합니다. 셸은 계속 실행됩니다. "
                                             "Homebrew를 쓴다면 brew upgrade --cask lyn으로 같은 일을 할 수 있습니다."),
        ("기존 셸 설정이 그대로 작동하나요?", "네. Lyn은 여러분의 설정으로 로그인 셸을 시작하며, 설정을 수정하지 않습니다. "
                                         "zsh는 따로 설정하지 않아도 명령 저널과 명령 색상 표시가 작동하고, fish 4는 "
                                         "그대로 작동하며, bash는 .bashrc에 한 줄을 추가해야 합니다(지원 페이지 참고)."),
        ("Claude Code와 함께 쓸 수 있나요?", "네. Claude Code는 탭과 창에 자체 아이콘이 붙고, Kitty 키보드 프로토콜로 "
                                           "Shift-Return이 작동합니다. Claude가 여러분을 찾으면 Lyn이 macOS 알림으로 "
                                           "알려 줍니다."),
        ("아직 없는 기능은 무엇인가요?", "Lyn은 버전 0.4이고, 딱 그 정도의 완성도입니다. Kitty 그래픽과 Sixel 이미지는 아직 "
                                     "지원하지 않으며, 오른쪽에서 왼쪽으로 쓰는 문자와 그 밖의 복잡한 문자 체계는 "
                                     "개선이 필요합니다."),
        ("누가 만드나요?", "덴마크의 Peter Theill이 자신이 매일 쓰는 터미널로 만들고 있습니다. Lyn은 데이터를 기기에 두는 "
                         "작은 앱 모음인 Lokal의 일부입니다."),
    ],
    "faq_more": f'다른 궁금한 점은 <a href="/support">지원</a> 페이지를 보거나 <a href="{REPO}/issues">GitHub</a>에 '
                f'이슈를 열어 주세요.',
    "cta_title": "조용하고, 빠르고, 여러분의 것.",
    "cta_text": "무료 · 오픈 소스 · Mac 밖으로 나가는 것은 없습니다.",
    "footer_tagline": "Mac용 조용하고 빠른 터미널.",
    "privacy_seo_title": "Lyn 개인정보 처리방침 – 계정, 텔레메트리, 네트워크 없음",
    "privacy_seo_description": "Lyn은 아무것도 수집하지 않습니다. 계정도 분석도 없으며, 직접 시작하는 업데이트 확인 외에는 "
                               "네트워크 요청을 보내지 않습니다. Lyn이 보관하는 것은 모두 여러분의 Mac에 남습니다.",
    "privacy_title": "개인정보 처리방침",
    "privacy_lead": "요약하면, Lyn은 여러분에 대해 아무것도 수집하지 않습니다. 계정도, 텔레메트리도, 자체 서버도 없습니다.",
    "privacy_body": [
        ("Lyn이 네트워크로 보내는 것", [
            "스스로 보내는 것은 없습니다. Lyn › Check for Updates…를 선택하면 Lyn은 GitHub에 최신 릴리스를 묻고, "
            "여러분이 확인하면 GitHub에서 내려받습니다. Lyn이 맺는 연결은 이것뿐이며, 여기에는 GitHub의 "
            "<a href=\"https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement\">"
            "개인정보 처리방침</a>이 적용됩니다.",
            "Lyn에서 실행하는 프로그램은 각자 연결을 맺습니다. Lyn은 그 연결을 보거나 기록하거나 중계하지 않고, "
            "프로그램이 출력한 텍스트를 그릴 뿐입니다.",
        ]),
        ("Mac에 남는 것", [
            "설정, 저장된 워크스페이스(탭, 이름, 색상, 분할, 폴더), Lyn의 셸 통합 파일, 여러분이 추가한 프로그램 "
            "아이콘은 ~/Library/Application Support/Lyn에 보관됩니다.",
            "명령 저널과 저널이 담는 출력은 창마다 메모리에만 보관되며, 창을 닫거나 Lyn을 종료하면 사라집니다.",
            "셸 도우미인 lyn-host는 다시 연 Lyn이 출력을 다시 보여 줄 수 있도록 각 셸 출력의 마지막 4 MB를 메모리에 "
            "보관합니다. 10분 안에 아무도 다시 연결하지 않은 셸은 종료되고, 그 출력도 함께 사라집니다.",
            "셸 자체가 기록을 남길 수 있으며, 이는 어느 터미널에서나 마찬가지입니다.",
        ]),
        ("Lyn을 보호하는 방법", [
            "Lyn은 Apple Developer ID로 서명되고 Apple의 공증을 받았습니다. 그래서 Mac은 이 앱이 우리가 만든 앱이며 "
            "누구도 변경하지 않았다는 것을 확인할 수 있습니다.",
            "lyn-host는 여러분의 Lyn에만 응답합니다. 즉, Mac의 같은 사용자이면서, Lyn 개발자가 Lyn의 번들 ID로 "
            "서명했다고 macOS가 확인한 프로세스만입니다. 다른 프로그램은 lyn-host를 통해 셸을 시작할 수 없습니다.",
            "업데이트는 Lyn 개발자가 서명하고 Gatekeeper가 허용한 경우에만 설치됩니다.",
            "Lyn 안의 프로그램이 보호된 폴더, 카메라, 마이크 또는 다른 앱에 접근하기 전에 macOS가 먼저 묻고, "
            "여러분이 결정합니다.",
            f"보안 문제를 발견하면 {M}으로 알려 주세요.",
        ]),
        ("다운로드", [
            "Lyn은 GitHub에서 직접 또는 Homebrew를 통해, 각 서비스의 약관에 따라 내려받습니다. GitHub는 릴리스 파일이 "
            "몇 번 다운로드되었는지 세지만, 누가 내려받았는지는 우리에게 알려 주지 않습니다.",
        ]),
        ("이 웹사이트", [
            "이 웹사이트는 쿠키를 사용하지 않으며, 분석이나 추적도 하지 않습니다. 웹사이트는 Cloudflare를 통해 제공됩니다.",
        ]),
        ("문의", [f"개인정보에 관한 질문은 {M}으로 보내 주세요."]),
    ],
    "support_seo_title": "Lyn 지원 – 오픈 소스 Mac 터미널 도움말",
    "support_seo_description": "Mac용 터미널 Lyn 도움말: 폴더 접근 권한, bash 통합, 프로그램 아이콘, Claude Code 알림, "
                               "글꼴 변경, Option 키 설정, 그리고 Lyn이 파일을 보관하는 위치를 안내합니다.",
    "support_title": "지원",
    "support_lead": f'Lyn은 오픈 소스이므로 질문과 버그는 <a href="{REPO}/issues">GitHub 이슈</a>로 올려 주시는 것이 '
                    f'가장 좋습니다. 그러면 다른 사람들도 답을 찾을 수 있습니다. {M}으로 메일을 보내셔도 됩니다.',
    "contact_issues": "버그, 질문, 아이디어",
    "contact_mail": "공개하고 싶지 않은 내용",
    "support_faq": [
        ("macOS가 Lyn이 폴더를 열어도 되는지 묻습니다", [
            "Lyn에서 실행하는 프로그램은 Lyn을 통해 보호된 폴더에 접근을 요청하므로, macOS에는 Lyn의 이름이 표시됩니다. "
            "작업하는 폴더에는 ‘허용’을 선택하세요. 나중에 시스템 설정 › 개인정보 보호 및 보안 › 파일 및 폴더에서 "
            "바꿀 수 있습니다."]),
        ("bash에서 명령 저널 사용하기", [
            "zsh는 설정이 필요 없고, fish 4는 그대로 작동합니다. bash에서는 ~/.bashrc에 다음 줄을 추가하세요:",
            "<code>[[ $TERM_PROGRAM == Lyn ]] &amp;&amp; source \"$HOME/Library/Application Support/Lyn/shell/lyn.bash\"</code>"]),
        ("프로그램에 아이콘 지정하기", [
            "Lyn은 프로그램이 들어 있는 앱의 아이콘이나, 프로그램과 이름이 같은 설치된 앱의 아이콘을 가져옵니다. 그 밖의 "
            "경우에는 프로그램 이름으로 된 PNG(예: <code>htop.png</code>)를 ~/Library/Application Support/Lyn/icons에 "
            "넣으세요. Lyn을 다시 시작하면 표시됩니다."]),
        ("Claude Code 알림", [
            "Claude Code에서 /config › notifications › iTerm2 (OSC 9)를 선택하세요. 그러면 보고 있지 않은 창에서 "
            "Claude가 여러분을 필요로 할 때 Lyn이 macOS 알림을 띄우고, 알림을 클릭하면 그 창으로 이동합니다."]),
        ("글꼴 바꾸기", [
            "~/Library/Application Support/Lyn/config.toml에 <code>font_family = \"JetBrains Mono\"</code>(또는 설치된 "
            "아무 글꼴 패밀리)를 추가하세요. 글꼴을 찾지 못하면 Lyn은 Menlo를 사용합니다. 글자 크기는 ⌘+와 ⌘−로 "
            "조절합니다."]),
        ("Option 키를 Meta로 쓰기", [
            "Emacs나 셸에서 Meta 단축키를 쓴다면 Settings(⌘,)를 열고 Keyboard에서 Option as Alt를 켜세요."]),
        ("셸은 어디로 갔나요?", [
            "Lyn이 종료된 뒤에도 도우미가 셸을 10분 동안 유지합니다. 그 안에 Lyn을 열면 모든 창이 그대로 돌아오고, "
            "그 뒤에는 창이 저장된 폴더에서 새로 시작합니다."]),
    ],
    "notfound_title": "페이지를 찾을 수 없습니다",
    "notfound_text": "찾으시는 페이지가 옮겨졌거나 존재하지 않습니다.",
    "notfound_home": "첫 페이지로",
}
