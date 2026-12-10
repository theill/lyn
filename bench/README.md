# Native comparison harness

This harness measures **process launch to an interactive PTY**, PTY/parser roundtrip response times, and memory. It does **not** measure physical keypress-to-visible-pixel latency. The ready event requires a 106 × 31 PTY and a cursor-position response, not a presented frame.

Use official vendor builds. The recorded run used Ghostty 1.4.0 and the exact Lyn binaries identified in the result manifest. Warp could not be validated because Computer Use denied access to its application; there is no Warp result or supported Warp runner here.

```sh
cargo build --release --bin lyn --locked
python3 bench/prepare.py --root /tmp/lyn-comparison \
  --lyn target/release/lyn --ghostty /Applications/Ghostty.app \
  --baseline dist/benchmarks/lyn-v01
LYN_BENCH_ROOT=/tmp/lyn-comparison python3 bench/run.py lyn lyn-v01 ghostty --start 40 --trials 7
python3 bench/summarize.py /tmp/lyn-comparison/results --start 40 --trials 7
```

Omit `--baseline` and `lyn-v01` if the previous build is unavailable. `LYN_BENCH_GRID=COLSxROWS` sets the grid Ghostty opens at and every probe waits for (default 106x31; Lyn 0.4's default window is 104x37). Run Lyn with an empty `HOME` so it neither restores nor reattaches your own workspace. Preparation writes only in the specified benchmark folder, copies app/binary files, and compiles two small C probes. It does not download software or edit shell/application settings. Python 3 and Xcode Command Line Tools are required. The app runner expects Lyn's default settings (Menlo 14, journal visible, 20,000-line scrollback); it rejects mismatched grid dimensions. Use a folder without an existing `probe.sock`; the runner owns that socket path.

The test shell has a private `ZDOTDIR` and executes the same raw-PTY probe in both apps. Ghostty disables default configuration and shell integration, uses Menlo 14, and has a 64 MB scrollback budget. Lyn's normal integration wrapper is still present; the probe replaces zsh before command hooks execute. Thus this is not a benchmark of a populated command journal or a user's shell plugins.

For each trial, seeded random order launches one app at a time:

1. Timestamp direct process launch using the monotonic clock. Wait for the final 106 × 31 terminal grid and a DSR response; report readiness in ms.
2. Send 200 alternating visible glyphs with cursor-position queries, separated by 10 ms, then settle for two seconds. Sample warmed idle memory.
3. After another second, send 1,020 glyph/query pairs at approximately 1 ms intervals. Discard 20 warm-up pairs, then report p50/p95/p99 of 1,000 parser/PTY responses.
4. Write exactly 20,000 identical 64-character lines (1,320,000 bytes including CR/LF), then fence with DSR. Report write-to-parser-fence throughput.
5. Settle two seconds, sample memory, repeat 1,000 timed responses, and stop only the spawned PID.

`proc_pid_rusage` records main-process RSS and physical footprint. Descendants are recorded separately and summed; shared memory can be counted more than once in the sum. A raw CPU accounting field is retained for debugging but is not interpreted or used in any performance claim. Physical footprint captures graphics allocations absent from ordinary RSS. Idle values remain highly variable on this machine; report ranges. `LYN_BENCH_PROFILE=1` adds `vmmap` diagnostics and **must not** be enabled for measurement runs.

Every JSON record includes commands, grid dimensions, trial number, timestamps, response errors, main/child memory samples, and process ID. Logs are captured separately. Summaries use the median of trial-level quantiles, not a fictitious pooled percentile. Do not run builds or unrelated stress workloads concurrently.

Limits: warm filesystem/driver caches, direct executable launch rather than Finder/Launch Services, no controlled display refresh or optical timing, equal terminal grids/fonts but unequal window pixel areas and UI chrome, short single-session workload, active desktop background load, no battery/energy result, no cold-boot startup result. Scrollback budgets differ in representation; both fit the workload, but retained content parity was not independently inspected in Ghostty. Changing these conditions requires a new experiment, not selective removal of inconvenient trials.

## User-run Warp probe

`manual.py` must be run by the user inside an already-open Warp session. Prepare it beside `run.py`, `memory`, and a `probe-manual` compiled from `probe.c`. It detects Warp among its process ancestors or accepts an explicit `--app-pid`. It runs one trial and saves `manual-results/warp-1.json`; `--trial 2` chooses another filename. `--name rex` (or `lyn`, `ghostty`, `iterm`) measures another terminal, `--runs 6` repeats and reports medians, and probes started in several terminals at once take turns; for terminals that keep shells in a background helper (Rex Server, `lyn-host`) it finds the app and records the helper's memory beside it. Use a fresh app session for independent repetitions. Arbitrary grid dimensions are recorded and not forced. Application startup is deliberately unmeasured. No account, telemetry, network request, settings change, or app launch is performed by the script.

## Optional bounded-history stress

After preparation, set `LYN_BENCH_STRESS_LINES=2000000` when running `bench/run.py lyn` to add two million lines after the standard workload. The probe emits `stress_throughput`, `stress_loaded` memory, and post-stress response quantiles. Use a different `--start` number to preserve previous results. Keep stress observations separate from ordinary trial summaries. The default probe has no additional stress phase.
