# Changelog

All notable changes to Lyn. Dates are when the change landed on `main`.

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
