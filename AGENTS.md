# AGENTS.md

Project instructions for coding agents working in this repository.

## Overview

`ncspot-sixel` is a Linux-first fork of [ncspot](https://github.com/hrkfdn/ncspot): a terminal Spotify client built on `librespot` and `cursive`. The fork adds:

- Native PipeWire audio sink (PulseAudio fallback retained)
- Sixel album art/thumbnails (`icy_sixel`; the old ueberzug backend is gone and `cover_backend` is ignored)
- Synced lyrics from lrclib.net with Spotify SpClient fallback
- Fixed-pane `[layout]` home screen, including a browser pane, tracks pane, info pane, lyrics pane, and queue
- Redesigned island-style player/status bar (`src/ui/statusbar.rs`)
- Smart shuffle, recommendations, and read-only playback-session support for Spotify-generated mixes/Blend playlists
- Configurable `[icons]` table and per-pane layout settings

Rust edition 2024, toolchain pinned in `rust-toolchain.toml` (1.95.0).

## Build, test, and verify

There is currently **no `scripts/verify.sh`**. Use the appropriate Cargo commands:

```sh
cargo build
cargo test
cargo build --release
```

- `cargo test` runs the in-tree unit tests (lyrics parsing, queue/shuffle logic, pagination, search results, configuration/serialization, Spotify API helpers, etc.).
- `cargo clippy` has known pre-existing failures in untouched UI files (`use_self`, collapsible-if, etc.). Do not treat unrelated clippy failures as regressions; scope checks to the area you changed.
- For changes that need a binary, rebuild with **default features** before smoke-testing: `cargo build --no-default-features ...` overwrites `target/debug/ncspot` and can remove features such as `cover`, `mpris`, or `pipewire_backend`.
- The default feature set is: `share_clipboard`, `pipewire_backend`, `pulseaudio_backend`, `mpris`, `notify`, `crossterm_backend`, `cover`.
- Live Spotify smoke tests use the user's real credentials in `~/.cache/ncspot/librespot/credentials.json` and `rspotify_token.json`. Do not delete/modify credentials, and restore the user's `~/.config/ncspot/config.toml` if a test appends keys to it.
- A read-only live mix compatibility check exists and requires an existing playback login:

  ```sh
  cargo test --bin ncspot live_saved_mixes_and_blend -- --ignored --nocapture
  ```

### Verification expectations

- For visual/UI changes, run unit tests, build, and do one crash-free launch. Do not build elaborate headless byte-scraping harnesses for appearance; hand the user a short checklist of exactly what to inspect in their sixel-capable terminal (colors, alignment, wrapping, icons, mouse feel, rendering).
- Reserve headless IPC/typescript testing for non-visual plumbing such as the PipeWire sink, lyrics fetching, or cache behavior.

### Headless TUI testing (plumbing only)

Run under a pseudo-terminal and drive via the IPC socket at `/run/user/1000/ncspot/ncspot.sock` (or the platform runtime dir):

```sh
script -qec 'stty cols 140 rows 40; TERM=xterm-256color ./target/debug/ncspot -d /tmp/log' /tmp/typescript
```

Send plain-text commands over the socket (`playpause`, `focus lyrics`, `open selected`, etc.) and assert on the typescript bytes if needed. For debug logs: `cargo run -- -d debug.log`.

## Architecture map

- `src/main.rs` — entry point, CLI subcommands (`info`, `authorize`), panic handler registration.
- `src/application.rs` — wires config, auth, Tokio runtime, Spotify, library, queue, IPC, MPRIS, Cursive UI, and the event loop.
- `src/config.rs` — TOML config, defaults, validation, user state, XDG path resolution. Keep `config.toml.example` and `doc/users.md` in sync with config changes.
- `src/spotify.rs` — player/session wrapper and public player commands; `src/spotify_worker.rs` owns the librespot `Player` loop and command coalescing.
- `src/spotify_api.rs` — Web API (rspotify/ureq) access; `session_playlists.rs` / `session_artists.rs` cover playback-session fallbacks and background loading.
- `src/queue.rs` — queue state, playback order, shuffle/smart shuffle, repeat, persistence. Read the locking rules below before editing.
- `src/library.rs` — library cache/refresh and models.
- `src/lyrics/` — lrclib client, Spotify fallback, LRC parsing; `src/ui/lyrics.rs` renders synced lyrics.
- `src/audio/pipewire_sink.rs` — in-tree PipeWire sink (`pipewire-rs`, needs feature `v0_3_77`).
- `src/ui/` — Cursive views: `layout.rs` / `panes.rs` home layout, `statusbar.rs` player bar, `browser.rs`, `tracklist.rs`, `listview.rs`, `cover/`, `contextmenu.rs`, etc.
- `src/ipc.rs`, `src/mpris.rs`, `src/sharing.rs` — remote control and sharing integrations.
- `src/events.rs` — internal event bus between worker/services and UI.
- `vendor/` — patched crates registered via `[patch.crates-io]` in `Cargo.toml`. Avoid changing unless the fix is intentional and documented.
- `xtask/` — packaging/man/completion generation (`cargo xtask --help`).

## Project-specific rules and pitfalls

### Queue locking (deadlock/crash prevention)

Rust `std::sync::RwLock` read locks are **not reentrant**, and queued writers block new readers.

- Never hold a `queue`, `current_track`, or `random_order` guard across calls to methods that acquire the same lock (e.g. `play()`, `next_index()`, `previous_index()`, `append()`).
- Snapshot values under short-lived scoped locks and drop guards before calling other queue methods.
- When acquiring multiple locks, use the established order: `queue.write()` first, drop it, then `random_order.write()`.
- Index accesses into `order`/queue must be bounds-safe during concurrent background appends (`order.get(pos)`, `position(...)`; avoid panics on index drift).
- Smart shuffle appends happen on a background thread and call `reshuffle()` after `append_all()` so suggestions are interspersed in playback order.

### Player worker and rapid skips

- `spotify_worker.rs` coalesces consecutive `Load` commands using `try_recv()`, keeping only the latest. Do not let multiple `player.load()` calls queue up against librespot.
- Stale librespot `EndOfTrack` / preload events are filtered by `current_play_request_id`; preserve this when changing load/skip handling.
- `vendor/cursive-0.21.1/src/backends/crossterm.rs` intentionally swallows terminal restore errors in `Backend::drop` (EIO after session death must not panic).

### Config and serialization

- Config is TOML; persisted state uses CBOR (`ciborium`) and must remain wire-compatible with existing `userstate.cbor`.
- New config fields should be optional/backward-compatible, defaulted sensibly, documented in `config.toml.example` and `doc/users.md`.
- COVERS: `cover_backend` is deprecated/ignored; sixel is always used. `cover_max_scale` still scales images.
- User state includes queue, current track, shuffle/order, smart shuffle visual, and last opened item; corrupted/out-of-range indexes should be clamped, not trusted.

### UI/rendering

- Cursive owns the terminal after `Application::new`; never print to stdout after creating Cursive (errors before that go to stderr).
- Pane layout is defined by `[layout]`; `panes` is the default initial screen. `layout.rs` and pane `required_size()` calculations must agree (e.g. statusbar height = `bar_height + 3`).
- The player bar is always the island layout; `StatusbarConfig.height` controls progress rows and `controls_style` controls button rendering.
- Terminal sixel capabilities are detected once at startup before Cursive owns the terminal.

### Networking and dependencies

- HTTP uses `ureq` with explicit `native-tls` via `utils::http_agent()`. Do not use rustls or the `ureq::get` shortcut for HTTPS (it cannot complete HTTPS without rustls in this setup).
- `rspotify` uses the `client-ureq` + `ureq-native-tls` features.
- `librespot-playback` uses `native-tls`. PipeWire support is via the optional `pipewire` + `rtrb` dependencies.
- Keep log noise low; never log authentication tokens or bearer credentials. `application.rs` suppresses `rspotify` HTTP debug logs for this reason.

## Working style

- Make the smallest possible diff; no drive-by refactors, renames, or reformatting.
- Follow existing module/style conventions and serde/config naming patterns.
- Preserve user work and untracked files. Do not commit or push unless explicitly asked.
- When changing behavior, update relevant docs (`doc/users.md`, `config.toml.example`, `README.md`) only where the change requires it.
- If a change touches queue/worker/cursive patches, explicitly verify the related crash scenarios or add focused unit tests.
