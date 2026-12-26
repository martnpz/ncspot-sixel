<div align="center" style="text-align:center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="images/logo_text_dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="images/logo_text_light.svg">
    <img alt="ncspot logo" height="128" src="images/logo_text_light.svg">
  </picture>
  <h3>An ncurses Spotify client written in Rust using librespot</h3>

  <img alt="ncspot-sixel home" src="images/home.png">
</div>

`ncspot-sixel` is a Linux-first fork of [ncspot](https://github.com/hrkfdn/ncspot)
tuned for Arch Linux x86_64, Hyprland/Wayland, Alacritty with sixel support,
and PipeWire. It is intentionally kept as a personal single-machine build:
macOS/Windows/BSD support and packaging scaffolding have been removed.

`ncspot` only works with a Spotify premium account as it offers features that are not available for
free accounts.

## Features
- Support for tracks, albums, playlists, genres, searching...
- Small [resource footprint](doc/resource_footprint.md)
- Vim keybindings out of the box
- IPC socket for remote control and MPRIS integration
- Native PipeWire audio sink with PulseAudio fallback
- Always-on sixel album art and thumbnails
- Nerd Font icons throughout the UI
- Synced lyrics pane
- Customizable multi-pane layout and player status bar
- Spotify recommendations and smart shuffle
- Desktop notifications and sharing to the system clipboard

## Configuration
A configuration file example is provided at
[`config.toml.example`](config.toml.example). The default location is
`~/.config/ncspot/config.toml`. Detailed configuration information can be found
[here](doc/users.md#configuration).

The fork's built-in defaults match the author's current preferences. Existing
configs may still set the removed `use_nerdfont` and `cover_backend` keys; they
are ignored.

## Building
Building requires a working [Rust installation](https://www.rust-lang.org/tools/install)
and the Linux build dependencies listed in [doc/developers.md](doc/developers.md).
To compile from source, run `cargo build --release`.

## Packaging
This is a personal fork and does not ship distribution packages. The Linux
x86_64 CI workflow builds and tests the binary from source.
