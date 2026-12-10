# Lyn performance — measured progress and remaining gaps

## Lyn 0.4.1, Ghostty, Rex and iTerm side by side (December 10, 2026)

The in-terminal probe (`bench/manual.py --runs 6`) in four terminals, taking turns one run at a time, all in the background on a busy Mac (load average 10–14): Lyn 0.4.1 with its shell in `lyn-host`, Ghostty 1.4.0 with default settings off and Menlo 14, a tab in a running Rex 1.0.1, and iTerm 3.7.9 with its default profile. Grids differ where a terminal offers no setting: Lyn and Ghostty 104 × 37, Rex 80 × 24, iTerm 80 × 25. Startup is not measured this way. Medians of six runs for Lyn, Ghostty and Rex, with the range of the output times:

| In-terminal probe, runs taking turns | Lyn 0.4.1 | Ghostty 1.4.0 | Rex 1.0.1 | iTerm 3.7.9 |
| --- | ---: | ---: | ---: | ---: |
| DSR response p50 / p95 / p99, idle | **27 / 41 / 69 µs** | 44 / 70 / 86 µs | 47 / 90 / 140 µs | 20–25 ms / 30–114 ms / 31–130 ms |
| DSR response p50 / p95 / p99, after 20,000 lines | **28 / 44 / 65 µs** | 38 / 60 / 89 µs | 44 / 93 / 175 µs | 22–105 ms / up to 126 ms / up to 160 ms |
| 1,320,000 bytes written → parser fence | 33.4 ms (29.0–34.7) | 36.1 ms (22.0–40.9) | 33.5 ms (30.4–37.2) | 35.1 and 114.9 ms |

- Lyn answers a query in about 60% of the time Ghostty and Rex take, with the smallest 99th-percentile delay of the four.
- Output has no winner among Lyn, Ghostty and Rex: the medians sit within 3 ms and every range overlaps. Ghostty's three runs spaced minutes apart took 22–25 ms and its three back-to-back runs 36–41 ms; Lyn and Rex stayed within 6–7 ms throughout.
- iTerm answers on its screen-refresh timer: about 20 ms per query when freshly opened, which is roughly 700 times Lyn's median, and 25–105 ms after minutes in the background. It completed two runs; a third exceeded the probe's three-minute limit. Its figures are ranges over those two runs, not medians.

Every terminal ran slower here than in the two-terminal rematch below, made an hour earlier under different load, so compare columns within a table and not across tables. [Raw records](benchmarks/2026-12-10/four-way).

## Lyn 0.4.1 against Rex 1.0.1 (December 10, 2026)

Eight runs of the in-terminal probe (`bench/manual.py --runs 8`) in each terminal, taking turns one run at a time, both apps in the background: a tab opened in a running Rex with its command-line tool, and a separate Lyn 0.4.1 with an empty home folder whose shell runs in `lyn-host`. Rex has no launch options for font or grid, so startup is unmeasured and the grids differ (Rex 80 × 24, Lyn 104 × 37). The Mac was busy with other work throughout (load average about 24), which lengthens every number here. Medians of the eight runs, with the range where it matters:

| In-terminal probe, 8 alternating runs | Lyn 0.4.1 | Rex 1.0.1 |
| --- | ---: | ---: |
| DSR response p50 / p95 / p99, idle | **24 / 35 / 46 µs** | 38 / 67 / 110 µs |
| DSR response p50 / p95 / p99, after 20,000 lines | **23 / 34 / 45 µs** | 38 / 68 / 111 µs |
| 1,320,000 bytes written → parser fence | 26.5 ms (20.9–30.5) | 29.2 ms (23.4–31.8) |

Lyn answers a query in about 63% of the time Rex takes, with less than half the 99th-percentile delay. On output Lyn's median is 9% lower and it was faster in five of the eight pairs, but the ranges overlap: a small edge, not an established win. Memory is not compared. [Raw records](benchmarks/2026-12-10/rematch).

What changed since 0.4.0, and what each was worth in back-to-back runs of the launch harness on the same busy Mac:

- Answers to the terminal's questions are written by the thread that parsed the question, and a hosted shell's terminal is read by Lyn itself, with a copy sent to `lyn-host` for replay. Median DSR response: 31–44 µs before, 20–23 µs after. A bare C responder on this Mac measures 19 µs, so little is left.
- Reads of a burst are paced. macOS hands over at most 1,024 bytes per read and takes one lock for the program's writes and the terminal's reads; reading the instant bytes arrive puts a read in the way of nearly every line a program prints. A bare C reader finished the workload in a median 26 ms reading eagerly and 18–20 ms waiting about 10 µs between reads; waiting 20 µs fills the kernel's buffer, puts the writer to sleep and takes 31 ms. Lyn's pause follows the size of the reads. Sustained output (500,000 lines): 41–52 MiB/s before, 52–64 MiB/s after.
- Lyn holds a latency-critical activity, so macOS no longer drops its threads to background priority about a minute after its windows are hidden. Before this, a hidden Lyn on this busy Mac kept its 26 µs median but its p99 went from 46 µs to 2–3 ms and the 20,000 lines took 37–56 ms.

The first Rex comparison earlier the same day (one run each, Lyn 0.4.0: 36 / 87 µs against Rex's 35 / 84 µs, 25.2 ms against 20.3 ms) is superseded by this one; its records are in [benchmarks/2026-12-10/manual](benchmarks/2026-12-10/manual).

## Lyn 0.4 (December 10, 2026)

Same machine (Apple M5 Max) and the same harness as the 0.2 run below, with one change: Lyn 0.4 has no status bar, so its default window holds a 104 × 37 grid, and both apps ran at 104 × 37 (`LYN_BENCH_GRID=104x37`). Seven launches each in seeded random order, Ghostty 1.4.0 from its official notarized disk image, Lyn from `target/release/lyn` with an empty home folder and its shell started directly (`LYN_NO_HOST=1`). Zero failed trials and zero response errors. Medians, with the range across trials:

| Metric | Lyn 0.4 | Ghostty 1.4.0 |
| --- | ---: | ---: |
| Process launch → ready PTY | **140.6 ms** (125.2–163.8) | 194.8 ms (185.6–199.0) |
| DSR response p50 / p95 / p99, idle | **31 / 49 / 60 µs** | 45 / 65 / 80 µs |
| DSR response p50 / p95 / p99, after 20,000 lines | **31 / 51 / 61 µs** | 43 / 66 / 78 µs |
| Warmed idle RSS | **103.2 MiB** | 121.1 MiB |
| RSS after 20,000 lines | 155.0 MiB | **138.3 MiB** |
| Physical footprint after 20,000 lines | 368.9 MiB | **226.9 MiB** |
| PTY output → parser fence | 41.4 MiB/s (38.4–42.5) | 43.5 MiB/s (32.2–46.7) |

Lyn reaches a ready shell about 28% sooner and answers DSR queries about 30% sooner. Ghostty keeps a much smaller footprint once scrollback is loaded. Throughput ranges overlap. Against Lyn 0.2, the median response fell from 42 to 31 µs and throughput rose from 27 to 41 MiB/s, though the grid differs (104 × 37 against 106 × 31). [Raw records and summary](benchmarks/2026-12-10/summary.json).

## Lyn 0.2 (November 5, 2026)

Measured November 5, 2026 on Apple M5 Max, 36 GiB RAM, macOS 27.2 (26B123), arm64, Rust 1.99.1. Lyn uses a release build with thin LTO. **Lyn has not established superiority over Ghostty and Warp.** The current build reaches a ready PTY sooner than Ghostty in this experiment, but Ghostty has substantially lower loaded memory and higher output throughput. Physical key-to-visible-pixel latency remains unmeasured.

## Repeated native comparison

Seven launches per build, one app at a time, in seeded randomized order. Both apps use Menlo 14, a 106 × 31 PTY, the same clean zsh startup/probe, and the same 20,000-line workload. No builds or `vmmap` captures ran during these trials. These are warm-cache direct executable launches, not cold boot or Finder launch measurements. The terminal grids match; outer pixel areas, line spacing, and UI chrome do not.

Values below are medians across seven trials. Memory is the main process; raw files also include descendants. A MiB is 1,048,576 bytes.

| Metric | Lyn 0.1 | Lyn 0.2 | Ghostty 1.4.0 |
| --- | ---: | ---: | ---: |
| Process launch → ready PTY | 143.4 ms | **141.6 ms** | 202.7 ms |
| Startup range | 133.8–174.1 ms | 122.8–239.6 ms | 187.1–232.4 ms |
| Warmed idle RSS | 175.5 MiB | **112.1 MiB** | 121.3 MiB |
| RSS after 20,000 lines | 227.7 MiB | 163.7 MiB | **138.7 MiB** |
| Physical footprint after 20,000 lines | 428.2 MiB | 363.6 MiB | **221.3 MiB** |
| Loaded footprint range | 427.7–451.8 MiB | 362.3–386.0 MiB | 220.9–222.1 MiB |
| PTY output → parser fence | **32.3 MiB/s** | 27.4 MiB/s | 30.6 MiB/s |

In this final sample Lyn 0.2 reaches readiness about 30% sooner than Ghostty. Relative to Lyn 0.1, idle RSS falls 36%, loaded RSS falls 28%, and loaded physical footprint falls 15%. Startup is essentially unchanged versus Lyn 0.1. Native output throughput did not improve and remains below Ghostty; the ranges overlap substantially (Lyn 0.2: 27.1–46.2 MiB/s, Ghostty: 29.9–50.5 MiB/s). The parser-only gain described below does not establish a full-application throughput gain.

Idle physical footprint is especially variable: Lyn 0.1 median 141.1 MiB (140.5–391.9), Lyn 0.2 median 89.5 MiB (75.8–327.0), Ghostty median 219.9 MiB (219.5–220.7). Do not infer a dependable idle-memory winner from these medians. Additional presentation warm-up did not eliminate the variation. Diagnostic `vmmap` samples showed large graphics allocations outside ordinary RSS; the exact driver behavior remains unresolved.

This table uses final trials 40–46, matching the packaged executable. The preceding seven-trial pass (30–36) is preserved separately and produced 125.2 ms readiness and 383.2 MiB loaded footprint for the earlier Lyn build, versus 186.2 ms / 222.4 MiB for Ghostty. The change between passes illustrates why a single launch or the most favorable pass should not be treated as a stable guarantee.

## Response times: what was actually measured

Each trial measures 1,000 cursor-position query responses before and after the scrollback load, discarding 20 warm-up pairs. An alternating visible glyph precedes each query. The timer starts when the child sends DSR and stops when the child receives the response. This exercises the PTY, parser, response queue, and scheduler. **It does not exercise native key delivery, wait for GPU presentation, or measure the time a person sees a character.**

The table shows the median of seven trial-level quantiles, not percentiles of a pooled dataset. Units are microseconds, not milliseconds.

| Phase / quantile | Lyn 0.1 | Lyn 0.2 | Ghostty 1.4.0 |
| --- | ---: | ---: | ---: |
| Idle p50 | 37 µs | 42 µs | 52 µs |
| Idle p95 | 53 µs | 56 µs | 73 µs |
| Idle p99 | 80 µs | 80 µs | 110 µs |
| After 20k lines p50 | 38 µs | 38 µs | 50 µs |
| After 20k lines p95 | 53 µs | 54 µs | 73 µs |
| After 20k lines p99 | 72 µs | 72 µs | 100 µs |

There were zero response errors in 42,000 timed responses. Short trials on an active desktop remain sensitive to scheduling and clock state. Earlier experimental runs produced lower absolute times for all apps; only the final protocol and trial set above are summarized here.

## Warp status

The official Warp 0.2026.11.03.17.08.stable_00 disk image was downloaded, its SHA-256 matched the vendor-package metadata, and the app signature verified. Computer Use refused application access with: “Computer Use is not allowed to use the app 'dev.warp.Warp-Stable' for safety reasons.” No alternative automation was used to circumvent that refusal.

The user agreed to run the probe manually. `bench/manual.py` collects memory and PTY response data inside an already-open Warp session; it never launches Warp. It records actual grid dimensions and explicitly sets application startup to unmeasured. Its process-tree totals include the Python driver and must not be compared directly to the automated tree totals. The user completed one run successfully, with zero errors in 2,000 timed responses. The actual grid was **124 × 47**, larger than the 106 × 31 controlled comparison. Existing application state and settings were not reset or independently verified. These results are exploratory and are not mixed into the seven-trial comparison.

| User-run Warp observation | Result |
| --- | ---: |
| Application startup | Not measured |
| Idle RSS / physical footprint | 431.3 / 1,016.5 MiB |
| Loaded RSS / physical footprint | 434.3 / 1,019.9 MiB |
| Idle PTY p50 / p95 / p99 | 34 / 46 / 72 µs |
| Loaded PTY p50 / p95 / p99 | 30 / 46 / 190 µs |
| PTY output → parser fence | 30.9 MiB/s |

The 127 ms ready event in this file measures only launching the probe inside the existing application. It is **not Warp startup**. [Raw user-run result](benchmarks/2026-11-05/warp-manual-1.json).

## Changes retained in 0.2

- Vectorized shell-marker scanning skips ordinary bytes when command capture is inactive or already full, while preserving fragmented control sequences and capture bounds.
- Shared, read-only mappings of macOS system fonts replace duplicate heap copies. Unicode fallback remains available.
- Keyboard input dispatch runs before GUI layout/paint, removing a frame of avoidable dispatch work. Output requests an immediate coalesced redraw. These are architectural changes; no optical latency gain is claimed.
- Scrollback search runs on a cancellable worker, checks generation changes, holds terminal locks for bounded chunks, and finds matches across soft wraps. It handles overlapping/wide-character matches and refreshes after new output. Closing/reopening search restarts a cancelled job.
- Modified F1–F12 and navigation keys, Meta-Enter/Space, and Control-Backspace have explicit encodings. Mouse reporting handles middle/right buttons, modifiers, and UTF-8 coordinates; legacy releases preserve modifier bits.
- HTTP(S) OSC 8 links support Command-click. Cached terminal layouts invalidate when display scale or font-atlas state changes.
- Unknown CLI arguments and missing `--directory` values return errors.

An experimental 64-buffer Metal command queue did not improve physical footprint and was removed. Extra device polling and a reduced font-atlas limit also did not provide a justified benefit and were removed. No global Cargo registry or vendor app files were patched.

## Validation

24 automated tests pass, along with `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`. Tests cover ANSI/cursor/alternate-screen behavior, fragmented Unicode, bounded history/capture, real PTY execution/resizing/interrupts, synchronized-output timeout recovery, paste isolation, keyboard/mouse encoding, background search/cancellation, font sharing, glyph grid alignment, display-scale invalidation, and unchanged-frame caching. An upstream future-compatibility notice remains in `block 0.1.6`.

Native UI validation confirmed wrapped search and search reopening, Unicode rendering, and expected bytes delivered to a live raw-PTY program for right click, middle click, Ctrl-click, Shift-F5, and Ctrl-C. `native-input.json` preserves that byte capture. Prior live checks covered zsh integration, Tab completion, vim, tabs, splits, palette, journal output, and selection. The 0.2 bundle is ad-hoc signed and verifies locally; it is not notarized.

## Bounded-history stress check

The final build received two million additional lines (132,000,000 bytes) after the standard 20,000-line load. RSS changed from 163.5 to 164.6 MiB; physical footprint changed from 382.8 to 379.8 MiB. The parser fence completed in 2.14 seconds and all 1,000 post-stress DSR responses succeeded (p50 15 µs, p95 43 µs, p99 56 µs). This is one short sustained-output/history-bound check, not a long-duration stability or cross-terminal result. [Raw stress record](benchmarks/2026-11-05/final/lyn-stress-2m.json).

## Reproduce and audit

- [Benchmark instructions](../bench/README.md)
- [Raw trial records and manifest](benchmarks/2026-11-05/final/manifest.json)
- [Machine-readable medians and ranges](benchmarks/2026-11-05/final/summary.json)
- `bench/prepare.py`, `bench/run.py`, `bench/probe.c`, `bench/memory.c`, `bench/summarize.py`
- The measured probe source is snapshotted alongside the data. The current probe additionally permits arbitrary grids for user-run manual comparisons and an optional larger stress workload; these extensions are inactive in the recorded comparison.
- The previous executable is preserved locally at `dist/benchmarks/lyn-v01`; hashes of both Lyn executables and the Ghostty executable are in the manifest.

The workload is 20,000 identical 64-character lines, 1,320,000 bytes with CR/LF. Lyn allows 20,000 history rows and Ghostty is configured with a 64 MB scrollback budget. Both budgets fit the intended workload, but retained-content parity in Ghostty was not independently inspected. This is one repetitive-text workload, not a general scrollback compression or command-journal benchmark.

## Remaining work before a superiority claim

1. Real key-to-visible-pixel p50/p95/p99 for all three apps under matched display conditions, with optical or independently validated presentation timing. PTY responses are not a substitute.
2. Warp startup and repeated controlled runs, following user-led access to the app.
3. Lower loaded graphics/scrollback memory and higher sustained output throughput; Ghostty currently wins both measured metrics.
4. Long-running stability, energy, shell/tool compatibility, native IME, terminal accessibility, rich emoji/complex scripts, Kitty keyboard/graphics and Sixel, session restoration, and nested/resizable splits.
5. Protected-folder consent: a workspace script previously stalled in the OS file-open call while the same `/tmp` script worked. Folder descriptions are bundled, but first-run permissions remain unverified and were not changed.

## Earlier parser-only microbenchmark

The prior `lyn-bench` result remains in [benchmark-results.txt](benchmark-results.txt): 8 KiB parser dispatch achieved median 187.2 MiB/s plain text, 158.8 MiB/s ANSI, and 199.7 MiB/s Unicode over five runs. That test compares dispatch strategies inside the terminal core; it excludes PTY transport, rendering, presentation, and app startup. It must not be substituted for the native comparison above.

## Final parser optimization experiment

Three paired rounds ran the before/after executables in randomized order; each executable reports a median of five internal runs. Median-of-round-median 8 KiB-batch throughput increased from 190.5 to 231.6 MiB/s for plain text (+22%), 167.3 to 182.3 MiB/s for ANSI (+9%), and 209.6 to 251.2 MiB/s for Unicode (+20%). The scope is parsing plus bounded command capture, not UI or PTY transport. [Raw paired experiment and binary hashes](benchmarks/2026-11-05/scan-experiment/manifest.json).
