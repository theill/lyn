Free and open source, MIT licensed.

Lyn is a terminal for macOS that was made for exactly one person: me. That is the point of it, and it is what I want to talk about.

Selfware

For as long as I've been writing software, a company has built one app for a million people, and each of us has bent our habits to fit it. You learn its shortcuts and live with the parts you don't like, because writing your own was never a real option. A terminal emulator used to be years of work.

That has changed. I was using Lyn as my everyday terminal about two hours after I started it. The total time I've put into it is still small, and it has shells that survive restarts, inline images, multiple windows and a signed, notarized release.

So my bet is that more of us will build our own versions of the software we use every day. I don't mean a plugin or a config file for someone else's app. I mean our own app, shaped around how one person works. I call it selfware: software you make for yourself.

What selfware looks like

Nobody voted on any of this. I wanted it, so it's there.

- My screen is full of panes running long-lived things, so tabs and pane headers show the real icon of the program in them. Run `claude` and you see Claude's icon.
- A tab with three panes shows three small icon cards, in the order of the panes, because I kept losing track of which tab held what.
- There is no status bar. I never looked at it.
- Splits stay even, unless I dragged a divider myself. Then Lyn leaves it alone.
- I rebuild Lyn many times an hour, so quitting it doesn't end my shells. A small helper keeps them running, and reopening Lyn brings every pane back with vim and the dev server still going.

Your list would be different. That's the idea.

It still has to be good

Selfware is no excuse for slow software. With Lyn, Ghostty and Rex taking turns on the same Mac, Lyn answered a program's question to the terminal in a median 27 µs, against 44 and 47 µs, and printing 20,000 lines was a tie. The method and raw numbers are in the repository.

Why it's open source

Partly because a terminal sees every password you type, so you should be able to read what it does. Mostly because selfware spreads by being copied. You shouldn't have to start from an empty folder. Fork Lyn, rip out what you don't like, and make it yours.

`brew install --cask theill/lyn/lyn`, or download the signed app from the latest release. macOS 12 or newer, Apple Silicon and Intel. It is version 0.4 and behaves like one.

The longer story, with a demo video: https://www.commanigy.com/blog/2026/12/10/i-built-my-own-terminal

https://github.com/theill/lyn
