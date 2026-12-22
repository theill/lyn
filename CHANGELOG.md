# Changelog

All notable changes to Lyn. Dates are when the change landed on `main`.

## 0.5.0 — 2026-12-22

- Panes move by drag and drop. Drag a pane by its header onto another pane to swap them, onto one side of it to dock there, or to the outer edge of the tab to fill a whole column or row. A preview shows where it lands.
- Synced panes. ⌘⇧I, or the button in the title bar, sends what you type and paste to every pane in the tab until you turn it off; git panes are left out.
- Send an answer to another pane. ⌘⇧E, or ↗ in the pane header, takes the selection or a program's latest answer and puts it into another pane with a line asking for a second opinion. ⇧-click leaves that line out, ⌥-click copies the answer instead, and `cross_check_prefix` in `config.toml` changes the line.
- Icons for more programs and for your projects. 126 built-in icons cover more than 350 command-line tools, and a prompt or dev server wears the project's own icon, found in its files or on the dev server running on your Mac.
- Icons from project websites, in Settings › General, also downloads an icon from the website a project's files name when its folder has none. It is off until you turn it on, so Lyn still goes online only when you check for updates.
- Tooltips, confirmations and update messages are native macOS ones, and a command's captured output opens in its own viewer with text you can select.
- Quitting with a command running keeps the workspace. Confirming Quit saved it and then saved it again without its tabs, so the next Lyn opened one empty tab while the shells waited unseen.
- Tabs a program writes while moving the cursor no longer push the rest of the line out of place.
- Settings has a new look and two new pages. Each page is a set of grouped cards under headings, with tiles in Lyn's tab colours in the sidebar. General shows Lyn's version and build with Check for Updates and when Lyn last asked, the language picker and a button that opens the program icons folder. Notifications turns notifications for finished commands on or off and sets how long a command must run (10 seconds by default), and turns program notifications, the Dock bounce and the sound on or off.
- Settings › Appearance picks the terminal font from the monospaced fonts Lyn can load and sets the line height (100–200 %), with a preview drawn as a Lyn pane.
- Settings › Terminal sets the cursor: block, bar or underline, steady or blinking, and whether programs such as vim may change it. A program that resets its cursor gets your choice back.
- Settings and Lyn exchange config.toml's fields as JSON, so a new setting needs one field on each side; a test checks that the two lists match.
- Lyn speaks twelve languages: English, Danish, Japanese, German, French, Spanish, Korean, Italian, Dutch, Swedish, Norwegian and Brazilian Portuguese. Menus, dialogs, Settings, the command palette, the journal, error messages, notifications and the permission prompts follow the language macOS picks for Lyn, including a per-app choice under System Settings › General › Language & Region; `-AppleLanguages '(ja)'` or `LYN_LANGUAGE=ja` tries one out. The translations are in `i18n/<language>.json`, keyed by the English text, so a string a language doesn't have yet shows in English; `scripts/i18n.py check` lists what each language is missing.

## 0.4.2 — 2026-12-10

- Inline images survive a restart. Reopening Lyn replays each shell's output in large pieces, and the keyboard-mode reset Lyn applies when a prompt returns was written into the middle of an image that spanned several of them: the rest of the image's data then filled the pane as text. The reset is now applied to the terminal directly.
- Images and emoji in panes restored at launch are drawn. Those panes were built before the library that draws them had loaded and were not built again until new output arrived.

## 0.4.1 — 2026-12-10

- Twice as quick to answer programs. When a program asks the terminal something (where the cursor is, a colour, the window size), Lyn now answers from the thread that read the question, and reads a hosted shell's terminal itself instead of through `lyn-host`. The median answer went from 31–36 µs to about 20 µs, the least macOS allows for a round trip through a terminal.
- Faster output. Lyn left a terminal no time between reads, so a program printing many short lines got a read in the way of nearly every line. It now reads in paced bursts that follow how full the kernel's small buffer is, and repaints once per burst: 15–25% more output per second in back-to-back runs.
- A hidden Lyn stays quick. macOS drops an app's threads to background priority about a minute after its windows are covered; on a busy Mac that stalled Lyn's output for milliseconds at a time. Lyn now tells macOS its work is the user's, so builds and agents in hidden panes run at full speed.
- `lyn-host` keeps the copy of the output that Lyn sends it while a Lyn is attached, and reads the terminal itself only while none is. Shells started by an older host stay reachable: a new Lyn finds them there and new panes start in the new host, so updating still ends nothing.
- `bench/manual.py --name rex` measures Rex (or any terminal) from inside one of its tabs, `--runs 5` repeats and reports medians, and `LYN_BENCH_GRID` sets the grid for the launch benchmark. `lyn-bench` gained the first-20,000-lines case.

## 0.4.0 — 2026-12-10

- Security: `lyn-host` serves only your own Lyn: same user, and macOS must confirm the connecting process is signed by Lyn's team with Lyn's bundle id (development builds check the Lyn beside the host instead), so no other program can start shells that would run with Lyn's macOS privacy permissions. Inline images are capped at 16 MB each and 64 MB per pane, and the emoji cache is bounded. Updates must meet a code-signing requirement for Lyn's team and bundle id.
- Lyn › Check for Updates… finds a newer release on GitHub when you ask, and installs it on your OK: downloaded, checked against Lyn's Developer ID team and Gatekeeper, swapped in, restarted, shells kept. It reaches a private repository through the GitHub CLI.
- Universal builds: `LYN_UNIVERSAL=1 ./scripts/bundle.sh` makes one app for Apple Silicon and Intel Macs.
- A Homebrew cask (`packaging/homebrew/lyn.rb`) and `scripts/cask.sh` to point it at each release, ready for a tap once the repository is public.
- Images in the terminal: iTerm2's inline image protocol (OSC 1337 File, as `imgcat` and many preview tools send). macOS decodes the image (PNG, JPEG, GIF, HEIC…), Lyn makes room for it at the cursor, and it scrolls with the text and comes back when the host replays a session. ⌘K clears images with the scrollback.
- Colour emoji, drawn by Apple Color Emoji in place of the outline glyphs, including flags and joined sequences such as 👩‍💻 that span cells. Symbols such as ✓ stay text unless they ask for emoji presentation.
- `font_family` in `config.toml` picks the terminal font by name ("JetBrains Mono", "SF Mono"), found in your, the system's and Terminal's font folders; Menlo otherwise.
- More windows. Shell › New Window (⌘N) opens another window with its own tabs, and a tab's right-click menu can move it, running shells and all, to a new window. Every window and its tabs are saved and come back with the workspace.
- Shell integration beyond zsh: Lyn reads the standard OSC 133 prompt and command marks and OSC 7 folder reports (fish 4 sends them by itself), and ships `lyn.bash` for bash. A pane whose shell doesn't send the command line is named after the program the kernel reports in the foreground.
- Notifications when a pane needs you. Programs that ask for one (OSC 9, OSC 777 notify, OSC 99, as Claude Code and others send) and commands that run 10 seconds or more and finish out of sight become macOS notifications, and their tab gets a dot. Clicking a notification brings Lyn forward on that pane.
- The Kitty keyboard protocol. Programs that ask for it (Claude Code, Neovim, Helix and others) get keys that legacy encodings merge, such as Shift-Return and Ctrl-I versus Tab, as CSI u sequences. When the shell's prompt comes back, Lyn turns the protocol off again, so a program that dies without doing so can't leave Ctrl-C broken.
- Shells survive Lyn. A small `lyn-host` process, shipped beside Lyn and started on demand, runs each pane's shell, so quitting, crashing or updating Lyn no longer ends them. The next Lyn reattaches each pane and replays its last 4 MB of output; closing a pane still ends its shell, and a shell nobody reattaches to within 10 minutes is ended.
- `LYN_DRIVE=<script>` plays keys, typed text, waits and screenshots against Lyn's own window, for checking interactions without a person at the keyboard. `scripts/smoke.sh` uses it, and a GitHub Actions workflow runs formatting, clippy, the tests, the native checks and the smoke test on every push.
- The app code is split into modules (actions, chrome, dialogs, header, icons, journal, panes, search), so `app.rs` is half its former size.
- New pane header buttons: split right and split below tint the half that becomes the new pane, zoom is four corner brackets that turn inward to restore, and all of them rest in a lighter grey that darkens on hover.
- A tab's icon stack shows each pane's own icon: the focused pane in front, then the panes after it in layout order, wrapping round, the way ⌘⌥→ visits them. Before, the cards behind the front one were blank.
- App icons are drawn whole on wide, rounded tiles the same shape as the terminal tile; the rest of the tile takes the icon's own background color.
- Icon stacks move: when focus moves to another pane, each card slides, lifts and turns to its new place in the stack. Switching tabs and pane header icons don't animate.
- Pane headers are taller, with even padding: the program icon is as far from the top as from the left, and the buttons on the right sit as far from the top as from the right edge.
- The icon stack has depth: each tile sits on a light rim with a soft shadow and a gloss over its top half, and the cards behind fan out to the right, each a little smaller, darker and further turned than the one in front.
- Closing a pane or a tab no longer asks first when a program is running in it; closing is deliberate. Quitting Lyn still asks while a command runs.
- The quit and multi-line paste confirmations are redesigned to match Lyn: a rounded card on a soft backdrop, the question and a line of explanation, and two buttons on the right with the confirming one filled. Return confirms, Escape cancels.
- Narrow panes keep their headers inside their own card: the name and folder end in an ellipsis, and the buttons that don't fit drop off, split right first, so close always stays.
- A program already running when Lyn starts now gets its icon. Lyn used to look it up before the icon library had loaded and remember that it had none.

## 0.3.0 — 2026-12-09

A new look for tabs and panes, and panes that are easier to work with.

### Tabs

- Tabs sit in one rounded track in the title bar and share it equally. The selected tab is a raised pill, and a hairline separates two resting tabs.
- Tabs are taller, with more room around the icon and title.
- Drag a tab along the track to reorder it. Dragging a tab also selects it.
- A tab's icon fans out one card per pane (up to three), so a split tab shows at a glance.
- A tab is named after what runs in its focused pane: the program in the foreground, or the shell and its folder at the prompt. A name you give the tab still wins.
- The right-click menu has Move Tab Left, Move Tab Right and Close Tab. Close Tab asks first when one of its panes is running a command.
- The command palette (⌘) and new tab (+) buttons sit at the right of the title bar.

### Panes

- Every pane is a rounded card with a gap around it.
- Every pane has a header with the program's icon, its name and folder, and buttons to split right, split below, zoom and close. The buttons show on the focused pane and the one under the pointer.
- Panes without focus are washed out, so the one you type into stands out.
- A pane takes on the background colour of the program running in it: the default background a program sets (OSC 11), or the colour it fills the whole screen with. The header switches to light text on a dark program.
- Zoom a pane to fill the tab, and restore it, with the header button, ⌘⇧↩ or Window › Zoom Pane. The layout underneath is kept.
- Splitting keeps a row or column of untouched panes even: two columns become three thirds. Closing a pane evens out the ones left beside it. Once you move a divider, those sizes are yours and stay.
- Panes slide to their new places when you split, close, zoom, restore or resize from the keyboard. Dragging a divider still follows the pointer directly.
- A tab holds up to 32 panes, up from four, in the app and in workspace files.
- Hovering a divider only changes the cursor; the blue line is gone.

### Icons

- Program icons are real app icons. Lyn looks for the icon of the app bundle the program lives in, then `~/Library/Application Support/Lyn/icons/<program>.png`, then an installed app with the program's name (`claude` gets Claude.app's icon). Programs without one show a terminal tile.

### Terminal

- Rows use the font's own line height instead of 1.5 times the text size, so text sits closer together and characters meant to join across rows meet.

### Removed

- The status bar at the bottom of the window. Errors it surfaced still show as an error message.

## 0.2.0

The release before this changelog: tabs and split panes, workspace restoration and project workspace files, the command journal, scrollback search, the git pane, native Settings, menu bar and command palette, light and dark appearance, and Developer ID signing. See the git history for details.
