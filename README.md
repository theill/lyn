# Lyn

**A quiet, quick terminal for macOS.** Lyn is Danish for lightning.

Written in Rust, with a Metal renderer, native macOS windows, and a real PTY. Inspired by Ghostty's restraint and Warp's command workflow. No AI, accounts, telemetry, web views, or network service.

![Lyn with three panes: git history, vim with its own dark background and a test run, under three named tabs](docs/lyn.png)

[Watch a one-minute demo](docs/screenshots/lyn-demo.mp4): a workspace is built, Lyn quits, and it reopens with every shell still running.

## Design

Lyn keeps the window calm and puts what runs in it first.

- **Tabs in a track.** Tabs share one rounded track in the title bar. Each is named after what runs in its focused pane, carries that program's real icon, and fans out one card per pane so a split tab shows at a glance. Drag tabs to reorder them.
- **Panes as cards.** Every pane is a rounded card with a header: the program's icon, its name and folder, and buttons to split right, split below, zoom and close. Panes without focus are washed out, so the one you type into stands out.
- **Programs set the colour.** A full-screen program that paints its own background, like vim with a dark colour scheme or a TUI agent, fills its whole card with it, header included.
- **Layout that moves.** Splitting keeps untouched rows and columns even, closing a pane evens out the rest, and panes slide to their new places. Zoom any pane to fill the tab and restore it with ⌘⇧↩.

![The same window in dark appearance](docs/screenshots/lyn-dark.png)

![Claude Code in one pane with its own icon in the tab and the header, an inline image and emoji in the other](docs/screenshots/agents.png)

## Install

### Homebrew

```sh
brew install --cask theill/lyn/lyn
```

The cask comes from the [theill/homebrew-lyn](https://github.com/theill/homebrew-lyn) tap. If Homebrew later calls the tap untrusted (for `brew info` or `brew upgrade`), `brew trust theill/lyn` lets it load.

### Download

Get **Lyn-macOS.zip** from the [latest release](https://github.com/theill/lyn/releases/latest), unzip it and drag **Lyn.app** into Applications. Releases are signed with Developer ID and notarized by Apple, so they open without a warning. Lyn runs on Apple Silicon and Intel Macs with macOS 12 or newer.

With the [GitHub CLI](https://cli.github.com) it is three commands:

```sh
gh release download --repo theill/lyn --pattern Lyn-macOS.zip --dir /tmp
```

```sh
ditto -x -k /tmp/Lyn-macOS.zip /Applications
```

```sh
open /Applications/Lyn.app
```

### Updating

Lyn › Check for Updates… asks GitHub for the newest release, only when you choose it. On your OK it downloads the release, checks that it is signed by Lyn's developer and accepted by Gatekeeper, puts it in place of the running copy and restarts. Your shells keep running through the restart.

Lyn makes no other network requests unless you turn on Icons from project websites in Settings › General (`website_icons = true`), which downloads a project's favicon from the website its files name.

With Homebrew, `brew upgrade --cask lyn` does the same. After a release, `scripts/cask.sh <version> --publish` points `packaging/homebrew/lyn.rb` at it and pushes it to the tap.

### Build from source

Building it yourself needs an Apple Silicon Mac, [Rust](https://rustup.rs) 1.88 or newer, Xcode with the macOS 26 SDK or newer (for the native SwiftUI Settings), and Python 3.

```sh
git clone https://github.com/theill/lyn.git
cd lyn
./scripts/bundle.sh
```

```sh
ditto dist/Lyn.app /Applications/Lyn.app
```

```sh
open /Applications/Lyn.app
```

`bundle.sh` makes a release build and puts `dist/Lyn.app` and `dist/Lyn-macOS.zip` next to it. `LYN_UNIVERSAL=1 ./scripts/bundle.sh` builds one app for both Apple Silicon and Intel Macs (it needs `rustup target add x86_64-apple-darwin`). To try Lyn without making the app, run it straight from Cargo:

```sh
cargo run --release -- --directory "$HOME"
```

To update, pull and bundle again, then quit Lyn and copy the new app over the old one:

```sh
git pull && ./scripts/bundle.sh && ditto dist/Lyn.app /Applications/Lyn.app
```

### Signing

Signing is automatic. When a Developer ID Application certificate is in your keychain, the bundle script signs Lyn with it under the hardened runtime, notarizes it and staples the ticket, so the zip opens on any Mac. Without one, it ad-hoc signs Lyn for your own Mac. `LYN_SIGN_IDENTITY` picks a signing identity (`-` forces ad-hoc), and `LYN_NOTARIZE=0` skips notarization. Notarization uses an App Store Connect API key: set `LYN_NOTARY_KEY_ID` and `LYN_NOTARY_ISSUER` in the environment or in `scripts/notary.local.env` (git-ignored), and `LYN_NOTARY_KEY` if the `.p8` file isn't at `~/.appstoreconnect/private_keys/AuthKey_<key id>.p8`. Developer ID builds carry the entitlements in `scripts/Lyn.entitlements`, so programs you run in Lyn can still ask for the camera, microphone, Apple events and personal data.

The bundle script also uses `sips`, `iconutil` and `codesign`, which macOS ships. Fonts are read from macOS at runtime and are not redistributed. `Cargo.lock` pins dependencies.

macOS controls access to protected folders separately. The app includes folder-access descriptions; you decide whether to grant access when macOS asks.

## What works

What changed recently is in [CHANGELOG.md](CHANGELOG.md).


- Real login shells, normal shell configuration, Ctrl-C/Ctrl-D, Tab completion, vim, alternate-screen applications, ANSI/256/truecolor output, wide characters and combining marks.
- Shells survive Lyn. Each pane's shell runs in `lyn-host`, a small process Lyn starts beside itself, so quitting, crashing or updating Lyn doesn't end your shells or the programs in them. The next Lyn reattaches every pane and replays the last 4 MB of its output, so scrollback and running programs such as Claude Code come back. Closing a pane ends its shell; a shell no Lyn reattaches to within 10 minutes is ended, and the host leaves when it has none. Set `LYN_NO_HOST=1` to run shells inside Lyn as before.
- Automatic workspace restoration: tabs, each pane’s folder, split proportions, active tab/pane, custom names, and color dots survive quitting. Panes whose shells the host still has are reattached; others start fresh in their saved folders.
- Project workspace files. Shell › Save Workspace As… (⌘⇧S) saves the window's tabs, names, colors, splits and folders to a file such as `familio.lyn-workspace`, at the top of the project's repository by default. Double-click it in Finder to open those tabs in Lyn; Shell › Open Workspace… (⌘O) does the same. If Lyn isn't running, the window holds just that workspace. If it is, the tabs open after the ones already there, and a workspace that is already open is shown instead of being opened twice. If a file can't be read, Lyn says why and leaves the window as it was. See [Workspace files](#workspace-files).
- More than one window: Shell › New Window (⌘N), or right-click a tab › Move Tab to New Window to take it and its running shells along. All windows and their tabs are saved with the workspace.
- Tabs and up to 32 nested split panes per tab. Split the focused pane right or below from the keyboard or the pane's header. A row or column you haven't resized stays even as panes come and go; once you drag a divider, Lyn keeps your sizes.
- Pane zoom: ⌘⇧↩, the header's zoom button or Window › Zoom Pane fills the tab with one pane and restores the layout underneath.
- Real program and project icons in tabs and pane headers. At the shell prompt or when running a dev server (`bin/dev`, `rails s`, `npm run dev`, `vite`, `uvicorn`, …), Lyn automatically picks up your project's own site or app icon (`apple-touch-icon.png`, `icon.png`, `favicon.ico`, web manifests, `.lyn/icon.png`, or the favicon of the dev server running on `localhost`). With Icons from project websites on (Settings › General, off by default), a project without an icon gets the favicon of the website in its `CNAME`, `.lyn-icon`, or `homepage` in `package.json` or `Cargo.toml`. For running tools, Lyn checks `~/Library/Application Support/Lyn/icons/<program>.{png,icns,jpg}` first, then the app bundle the executable lives in, then an installed macOS app matching the program or a known CLI alias (`claude` → Claude.app, `code` → Visual Studio Code.app), and finally a built-in library of 126 vector icons covering 350+ CLI tools, languages, AI agents, editors, databases and versioned binaries (`python3.12`, `ruby`, `rvm`, `cargo`, `nvim`, `docker`, `psql`, `ssh`, …). Drop a PNG into that folder to override or add any program's icon.
- A zsh command journal with exit status, duration, directory, copy command, insert for editing, and captured output with copy support.
- Command coloring while you type in zsh. A word in command position turns green once zsh can run it: PATH programs, builtins, aliases, functions and keywords. Set `LYN_COMMAND_STYLE` in your `.zshrc` to restyle it (for example `fg=cyan,bold`) or to `none` to turn it off. If you already load zsh-syntax-highlighting or fast-syntax-highlighting, Lyn leaves highlighting to it. Requires zsh 5.9, which macOS ships.
- Up to 500 journal entries and 32 KiB of captured output per command. Truncation is visible. Captured output is reconstructed at 120 columns and is intended for ordinary command output, not a replay of interactive applications.
- 20,000 scrollback lines by default, configurable up to 100,000.
- Cancellable background scrollback search, including matches across soft-wrapped lines and history outside the viewport. Results refresh as output changes and are capped at the 2,000 most recent matches. Queries are limited to 4,096 characters.
- Mouse selection, double-click word selection, triple-click line selection, clipboard copy/paste, wheel scrolling, SGR/legacy/UTF-8 mouse reporting with left, middle, right buttons and modifiers, and Shift to select instead of sending mouse input to applications.
- ⌘-click HTTP(S) OSC 8 links, modified function keys and navigation keys.
- The Kitty keyboard protocol (disambiguated keys), for programs that ask for it: Shift-Return, Ctrl-I versus Tab, Escape and modified keys arrive as CSI u sequences. Lyn turns it off again when the shell prompt returns.
- Bracketed paste, with a preview before multi-line paste into programs that haven't enabled it. Pasting is capped at 1 MiB.
- Drag and drop: files dropped on the window are typed into the active pane as shell-escaped paths, so tools like Claude Code can attach them.
- A git pane on ⌘G: [gitglance](https://github.com/theill/gitglance) for the focused pane's repository opens on the right, with its pending changes, unpushed and incoming commits, and commit, push and pull. When that shell `cd`s into another repository, the pane switches to it. Esc in gitglance or ⌘G again closes it, and it isn't saved with the workspace. It needs gitglance 0.3 or newer, found through your login shell's PATH; without it, the pane says how to install it.
- Images: iTerm2's inline image protocol (OSC 1337 File, used by `imgcat` and many preview tools), with `width`/`height` in cells, pixels, percent or `auto`. Images sit in the scrollback and scroll with the text.
- Colour emoji (Apple Color Emoji), including flags and joined sequences such as 👩‍💻.
- Choose the terminal font and line height in Settings › Appearance (or `font_family = "JetBrains Mono"` and `line_height = 1.2` in `~/Library/Application Support/Lyn/config.toml`); Lyn finds fonts in your, the system's and Terminal's font folders and uses Menlo otherwise.
- System Menlo terminal text by default, San Francisco interface text, system Unicode fallback, command palette, and native SwiftUI Settings.
- A block, bar or underline cursor, steady or blinking, in Settings › Terminal. Programs such as vim may change it as they work unless you turn that off.
- A native macOS menu bar with Shell, Edit, View and Window menus. Every Lyn command is there with its shortcut, alongside the standard Hide, Minimize, Zoom, Full Screen and window list.
- Twelve languages: English, Danish, Japanese, German, French, Spanish, Korean, Italian, Dutch, Swedish, Norwegian and Brazilian Portuguese. Menus, dialogs, Settings, the command palette, the journal, error messages, notifications and permission prompts follow the language macOS picks for Lyn, including a per-app choice under System Settings › General › Language & Region. `LYN_LANGUAGE=ja` (or `-AppleLanguages '(ja)'`) tries one out. See [Translations](#translations).
- Light and dark appearance. By default Lyn follows macOS, including automatic switching during the day; Settings can pin Light or Dark. Programs that ask for the terminal's colors (OSC 10/11) get the current palette.
- The bell and notifications. When a program rings the bell in a pane you aren't looking at, the tab and pane show a small dot until you look, and while Lyn is in the background the Dock icon bounces once. When a program asks for a notification (OSC 9 as iTerm2 takes it, OSC 777 notify as Ghostty and urxvt take it, or Kitty's OSC 99), or a command that ran 10 seconds or more finishes out of sight, Lyn posts a macOS notification; clicking it shows that pane. Point Claude Code at it with `/config` › notifications › iTerm2 (OSC 9).
- Window size in pixels: the PTY and CSI 14 t report the real cell size in device pixels, for programs that size images or layouts by pixels.

Other shells: Lyn also reads the standard OSC 133 prompt and command marks and OSC 7 folder reports, which fish 4 sends by itself and many prompt tools and remote shells send too, so the journal, pane names and long-command notifications work there. For bash, add `[[ $TERM_PROGRAM == Lyn ]] && source "$HOME/Library/Application Support/Lyn/shell/lyn.bash"` to `~/.bashrc`.

The command journal is local to each pane and kept only in memory. Your shell may independently persist its own history. Shell integration uses files in `~/Library/Application Support/Lyn/shell`; it sources your existing zsh startup files and does not edit them. Other shells work as terminals without the journal. SSH sessions do not automatically install remote integration.

Workspace changes are saved in the background to `~/Library/Application Support/Lyn/workspace.json`, with an immediate flush on quit. Closing a pane removes it from the saved workspace. Unavailable folders fall back to your home directory. Invalid workspace files are preserved without overwriting them. An explicit `--directory PATH` launch starts an isolated workspace without restoring or replacing the normal saved workspace.

## Translations

Every visible string is written in English in the code: Rust passes it through `t("…")` or `tf("…", …)` (src/i18n.rs), and the Swift windows use SwiftUI literals or `L("…")`. The translations are in `i18n/<language>.json`, one map per language from the English text to the translation. A string a language doesn't have yet shows in English, so a pull request with new text never waits for twelve translations. `python3 scripts/i18n.py check` lists what each language is missing; `cargo test` checks that every translation keeps its `{placeholders}`. `scripts/bundle.sh` turns the same files into each `<language>.lproj` in the app, which also makes macOS's own menu items and the permission prompts follow the language.

## Workspace files

A workspace file is TOML that you can edit by hand. Folders are relative to the file, so it can be committed with the project. They can also be absolute or start with `~/`.

```toml
[[tab]]
name = "API"
color = "Sky"          # Sky, Sage, Sand, Rose, Lavender or Slate
folder = "api"

[[tab]]
name = "Web"
split = "right"        # or "below"
ratio = 0.6            # optional, the first pane's share
panes = [{ folder = "web" }, { split = "below", panes = [{ folder = "." }, { folder = "~/notes" }] }]
```

Every key is optional. A tab without a name is titled after its folder, and a missing folder means the file's own folder. Each split has exactly two panes, and a tab holds up to 32. Running programs are not part of a workspace.

## Keyboard

| Shortcut | Action |
| --- | --- |
| ⌘T | New tab, inheriting the current directory |
| ⌘N | New window |
| ⌘O | Open a workspace file |
| ⌘⇧S | Save the window's tabs as a workspace file |
| ⌘⇧R | Rename tab and choose its color |
| ⌘W | Close active pane |
| ⌘D / ⌘⇧D | Split right / below |
| ⌘⇧↩ | Zoom the focused pane to fill the tab, or restore it |
| ⌘⌥+ / ⌘⌥− | Grow / shrink the focused pane by 40 points |
| ⌘⌥← / ⌘⌥→ | Focus pane to the left / right |
| ⌘⌥↑ / ⌘⌥↓ | Focus pane above / below |
| ⌘⇧→ | Focus pane to the right (alternate shortcut) |
| ⌘1…9 | Select tab |
| ⌘⇧[ / ⌘⇧] | Previous / next tab (also accepts { / }) |
| ⌘P | Command palette |
| ⌘⇧I | Sync typing to every pane in the tab |
| ⌘⇧E | Send the pane's last answer to another pane |
| ⌘F | Search scrollback |
| ⌘G | Open or close the git pane (gitglance) |
| ⌘⇧H | Toggle command journal |
| ⌘C / ⌘V | Copy selection / paste |
| ⌘K | Clear the screen and scrollback (full-screen programs such as vim are left alone) |
| ⌘+ / ⌘− / ⌘0 | Increase / decrease / reset text size |
| ⌘, | Settings |
| ⌘Q | Quit (asks first while a command is running) |
| Shift-PageUp / Shift-PageDown | Scrollback by page |
| Esc | Return from scrollback or dismiss search |

Drag a tab to move it along the track. Right-click a tab to rename it, change its color, move it left or right, or close it (Lyn asks first if a command is running in it). Double-click a tab to edit its name and color in a native sheet. Choose from six muted colors or None; only a small dot beside the tab title changes. Leave the name empty to restore the current folder title. Custom names and colors last for the lifetime of the tab, including across pane splits and directory changes.

Drag the empty part of the tab bar to move the window, and double-click it to zoom, like a title bar. Lyn does what macOS is set to do there (System Settings › Desktop & Dock › “Double-click a window’s title bar to”). Full screen is ⌃⌘F or View › Enter Full Screen.

Drag any split divider to resize it. ⌘⌥+ / ⌘⌥− adjust the focused pane at its nearest split by 40 logical pixels (macOS points), with minimum pane sizes of 120 points wide and 80 points tall when space permits. Split proportions survive window resizing.

Pane navigation follows the visible layout and stops at the edge without wrapping. Each split divides the focused pane; if the row or column it sits in still has even sizes, all its panes share the space evenly again, and closing a pane does the same for the panes left beside it. Closing a pane with a running journal command asks for confirmation, and so does quitting while one runs. Quitting ends all sessions. Your shell's Option key behavior is preserved by default; enable Option-as-Alt in Settings if you use Meta shortcuts.

Settings open in a separate native macOS window with General (version, Check for Updates, language, program icons), Appearance, Terminal, Notifications (long commands, program notifications, the Dock bounce and sound) and Keyboard sections. The sidebar uses Liquid Glass on macOS 26 and newer, with native vibrancy on older systems. Lyn's SwiftUI library loads only when Settings or the command palette first opens; the menu bar is a small AppKit library that loads just after the first frame. The terminal remains Rust / Metal. Text size, appearance, the journal, and Option-as-Alt update immediately. Shell and scrollback changes apply to new sessions. Settings are saved atomically to `~/Library/Application Support/Lyn/config.toml`. The bundle includes `Contents/Frameworks/libLynSettings.dylib` and `libLynMenu.dylib`; direct Cargo builds find them in their build output.

## Speed and validation

See [PERFORMANCE.md](docs/PERFORMANCE.md) for methodology, measurements, and boundaries. The important implementation choices are:

- Blocking PTY reads and input queues: no idle polling loop.
- Batched parsing on a separate thread, bounded lock durations, and coalesced redraw requests.
- Only the visible viewport is snapshotted. Layout and paint shapes are cached until output, selection, size, or font changes.
- ASCII runs share text layouts instead of issuing one layout per cell. Wide glyphs retain terminal-cell positioning.
- Immutable completed transcripts are shared; the journal is refreshed by revision instead of copied every frame.
- Memory-mapped system fonts shared for the process lifetime; no duplicated font-file buffers.
- Keyboard dispatch before UI layout and immediate, coalesced output redraw requests.
- A program's questions to the terminal are answered by the thread that read them, with no hand-off to another thread.
- Reads of a burst of output are paced to how full the kernel's small buffer is, so the printing program is not interrupted at every line.
- Lyn keeps its thread priority when its windows are hidden, so work in covered panes is not slowed.
- Metal presentation with a single queued frame, release LTO, and a stripped executable.

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release --bin lyn-bench
```

Tests cover parser behavior, input routing, scrollback bounds, real PTY execution/resizing/interrupts, synchronized-output timeout recovery, bounded command transcripts, and cached rendering. Live Mac checks covered zsh, Tab completion, vim editing and exit, tabs/splits, palette, search, Unicode, and output inspection.

## Honest limits

This is a working 0.4 release. A reproducible comparison against Lyn 0.1 and Ghostty 1.4 is recorded in [PERFORMANCE.md](docs/PERFORMANCE.md), including startup readiness, PTY response times, RSS, and physical footprint. With Lyn 0.4.1, Ghostty 1.4 and Rex 1.0.1 taking turns on a busy Mac, Lyn answered terminal queries soonest (27 µs median against 44 and 47 µs), and output speed was a tie. Lyn also starts sooner than Ghostty, while Ghostty uses less memory under load. Superiority over Ghostty and Warp overall has **not** been established. Warp was measured only once, in an exploratory memory/PTY probe at a different grid size. Warp startup and real key-to-visible-pixel latency remain unmeasured.

Still missing: Kitty graphics protocol and Sixel (Lyn shows images through iTerm2's inline image protocol), comprehensive complex-script shaping, full terminal-content accessibility, and exhaustive keyboard/mouse compatibility coverage. IME commit/preedit plumbing exists, but needs native input-method validation.

The terminal core is [Alacritty Terminal](https://docs.rs/alacritty_terminal/0.26.0/alacritty_terminal/), PTYs use [portable-pty](https://docs.rs/portable-pty/0.9.0/portable_pty/), and the UI uses [egui/eframe](https://docs.rs/eframe/0.33.3/eframe/). Upstream notices are included in the app's Resources/Licenses directory. Lyn's source is MIT licensed.

Scripted runs: start Lyn with `LYN_DRIVE=<script>` and it plays the script against its own window, one step per line: `wait <ms>`, `key cmd+d` (cmd, shift, alt, ctrl plus a key), `text <words>` typed into the focused pane, `shot <file.png>` for a screenshot, and `quit`. `./scripts/smoke.sh` uses this to split, move focus, open a tab and run a command in a throwaway home, and checks every screenshot was taken. CI (`.github/workflows/ci.yml`) runs formatting, clippy, the tests, the native checks and the smoke test on every push.

Native Settings, command-palette and menu-bar regression checks (mock persistence; no user settings changed): `./scripts/test-native-settings.sh`.

The ⌘P command palette is a native SwiftUI glass panel with immediate search focus, command aliases, arrow-key selection, Return to run, and Escape or a second ⌘P to dismiss. It closes when focus leaves the panel. Its command catalog comes from the Rust action dispatcher.
