Free and open source, MIT licensed.

Lyn is a terminal for macOS that was made for exactly one person: me. I think more of us will build our own versions of the software we use every day, shaped around how one person works. I call it selfware, and Lyn is mine. It is open source so you can take it apart and build yours.

It is written in Rust with a Metal renderer and native macOS windows, and I was using it as my everyday terminal about two hours after I started it.

See what runs where

- Tabs and pane headers show the real icon of the program running in them. Run `claude` and you get Claude's icon; drop a PNG named after any other program into Lyn's icons folder and it gets one too.
- A tab with three panes shows three small icon cards, in the order of the panes.
- Every pane is a rounded card. A program that paints its own background, like vim with a dark colour scheme, fills its whole card, and panes without focus are slightly greyed.
- Splits stay even: two columns become three thirds, unless you dragged a divider yourself. Up to 32 panes, and any pane zooms to full size and back.

Shells survive a restart

A small helper keeps your shells running when Lyn quits, crashes or updates. Reopen Lyn and every pane is back with its output, vim and your dev server still running. The helper only talks to a Lyn signed by the same developer, so no other program can borrow your terminal's permissions.

Quick, and measured

With Lyn, Ghostty and Rex taking turns on the same Mac, Lyn answered a program's question to the terminal in a median 27 µs, against 44 and 47 µs. Printing 20,000 lines was a tie between the three. Lyn launches to a ready shell in 141 ms. The method and the raw numbers are in the repository.

Also in there

- Inline images (iTerm2's protocol), colour emoji and the Kitty keyboard protocol
- A command journal with each command's result and duration, kept in memory only
- Search, a command palette, project workspace files and multiple windows
- Notifications when a command finishes in a pane you aren't looking at
- No accounts, no telemetry, no network requests apart from the update check you start yourself

Try it

`brew install --cask theill/lyn/lyn`, or download the signed and notarized app from the latest release. It runs on macOS 12 or newer, on Apple Silicon and Intel.

It is version 0.4 and behaves like one: Kitty graphics and Sixel are missing, and complex scripts need work. Issues and pull requests are welcome. What I would like most is to see your fork.

https://github.com/theill/lyn
