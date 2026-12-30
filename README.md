# Launcher duel 2: Rattle vs Blood vs Rust

The same small macOS launcher in the style of Raycast, built four times: in Rattle, in Blood, and in Rust with GPUI and with Rune. Made for a [Nick Builds video](https://youtu.be/y8780CwO0R8), the follow-up to [Rune vs GPUI](https://github.com/nick-friedrich/launcher-duel). Not connected to Raycast.

**Who makes what:** Claude, a model from Anthropic, wrote this code. Rattle comes from Anthropic too. Blood and Rune come from the team behind OpenCode. The raw numbers and the measuring tool are here so you can check them.

- `rattle-app/`: Rattle, through an [unofficial Mac port](https://github.com/xymoxy/rattle) at `35ec6e719`. Rattle officially supports x86-64 Linux only. Shortcut ⌃⌥T.
- `blood-app/`: Blood 0.0.25. Shortcut ⌃⌥B. Not tried with 0.0.26, which changes some of the UI API.
- `rust/`: the two Rust launchers from the first video. Only the choice of display is different. Shortcuts ⌃⌥G (GPUI) and ⌃⌥R (Rune).
- `compare/`: the same searches and calculations in Rust, Rattle and Blood.
- `measure/`: tool, scripts and raw data.

## Build and run

`--show` opens the panel at once. `LAUNCHER_DEMO=1` uses made-up clips instead of your clipboard.

- **Blood:** `blood-app/build.sh`, then `blood-app/out/launcher-blood --show`. `blood test` in that folder runs 11 tests.
- **Rust:** `cargo run --release -- --show` in `rust/gpui-app` or `rust/rune-app`.
- **Rattle:** check out the port at the commit above and build its compiler with `rattle/bootstrap/macos/rebuild_local.py` (the released v0.1.4 crashes when macOS calls back into Rattle). Put the checkout in `.toolchain/rattle`, create `.toolchain/tmp`, then run `rattle-app/build.sh` and `rattle-app/out/launcher-rattle --show`. `rebuild.sh` is how I ran the compiler build. The scripts put the port in a sandbox without internet, see `box.sb`.

## What is proved, and what isn't

`rattle-app/prove.sh` proves the four small functions in `rattle-app/pick`: whatever arrow key you press, the selected result exists. The proof goes down to Rattle's intermediate code (MIR). It does **not** cover the rest of the app, the Mac port's ARM64 back end, macOS or AppKit. The app itself is built with `--unproved`, and the proof is a separate step.

The same planted bug, `<` turned into `<=`:

- **Rattle:** `rattle-app/prove.sh "$PWD/rattle-app/pick/bug/lib.rt"` ends with NOT PROVED and a counterexample: 1 result, 0 selected.
- **Blood:** `git apply planted-bug.patch` and build. It compiles. Type `6*7`, press the down arrow, and the app stops with `ensures_violation`. Blood checks `requires` and `ensures` while the program runs, in release builds too.

## Do they agree?

`compare/run.sh`: all 17,576 searches give identical results. Of 9,126 calculations, 5 differ between Rust and Rattle and 6 between Rust and Blood, always in the last digits of a power. The exact answers lie halfway or almost halfway between two floating-point numbers, so these are rounding ties and not mistakes. The list of apps in there is the one that comes with macOS.

## Measurements

| Median | GPUI | Rune | Rattle | Blood | Samples each |
|---|---|---|---|---|---|
| Clean release build | 100.2 s | 120.3 s | 5.8 s | 5.3 s | 3 |
| Release rebuild after changing one word | 2.0 s | 3.8 s | 6.0 s | 1.3 s | 5 |
| Shortcut to panel | 36.6 ms | 43.5 ms | 34.5 ms | 35.7 ms | 26 |
| Key to new results | 21.2 ms | 25.0 ms | 24.5 ms | 19.6 ms | 26 |
| Program start to panel | 296 ms | 321 ms | 253 ms | 319 ms | 10 |
| Skipped refreshes per resize (mean) | 4.5 | 0.3 | 2.7 | 2.2 | 28 |
| Memory open / hidden | 119 / 69 MB | 139 / 64 MB | 126 / 78 MB | 125 / 117 MB | 2 |
| CPU while hidden | 0.05 % | 0.01 % | 0.02 % | 0.41 % | 2 |
| Program file | 23.6 MB | 37.7 MB | 0.7 MB | 2.4 MB | |

MacBook Air M4, external display at 120 Hz, macOS 27.2.1, on power, Dec 29, 2026. Rust uses the default release profile plus `strip`.

- One refresh takes 8.3 ms, so a few ms between two launchers are not a ranking.
- Rattle builds everything again each time, including its standard library. The others keep what didn't change.
- Not like for like: Rattle uses Apple's text field and draws through AppKit. The others bring their own drawing. Rune moves a panel inside a fixed window, the others resize the window.
- Blood's panel zooms in when it opens. The table counts the first frame, which is already readable.
- Rattle and Blood read their emoji list from a 62 KB file next to the program.
- The measuring scripts use workspace 9 of the Wimi window manager and the screen positions of my displays. Adjust both for your Mac.

`emoji.tsv` is exported from the Rust crate [`emojis`](https://crates.io/crates/emojis) with `shared/export`.
