# Development

This fork targets Arch Linux x86_64, Hyprland/Wayland, Alacritty (or another
sixel-capable terminal), and PipeWire. macOS, Windows, BSD, PortAudio, and Rodio
support have been removed.

## Prerequisites
- A working [Rust installation](https://www.rust-lang.org/tools/install)
- `pkgconf`
- Linux development headers for the build/runtime dependencies:
  - Arch and derivatives:
    ```sh
    sudo pacman -S dbus libpulse pipewire libxcb ncurses openssl
    ```

## Debugging
For simple debugging, you can pass a debug log filename:

```sh
cargo run -- -d debug.log
```

It can be difficult to debug a TUI application as it might not run well in an IDE terminal or the
terminal could be used by the text editor. It is however possible to run ncspot in its own process
and attach a debugger. On Linux this can be achieved with `gdb` or `lldb`. It is important that
[ptrace](https://www.kernel.org/doc/html/latest/admin-guide/LSM/Yama.html) is disabled for this to
work. To disable it, execute `echo 0 | sudo tee /proc/sys/kernel/yama/ptrace_scope`. This will allow
any process to inspect the memory of another process. It is automatically re-enabled after a reboot.

If ncspot has crashed you can find the latest backtrace at `$NCSPOT_CACHE_DIRECTORY/backtrace.log`.
The cache directory can be shown by running `ncspot info`.

## Compiling
Clone and build locally:

```sh
git clone <this fork>
cargo build --release
```

The binary requires a sixel-capable terminal and a Nerd Font.

## Audio Backends
The native PipeWire sink is the default. The librespot PulseAudio backend is
kept as an emergency fallback (enabled by the `pulseaudio_backend` feature and
selectable with `backend = "pulseaudio"` in the config).

## Features
Default features: `share_clipboard`, `pipewire_backend`, `pulseaudio_backend`,
`mpris`, and `notify`.

| Feature             | Default | Description                                                                                |
|---------------------|---------|--------------------------------------------------------------------------------------------|
| `pipewire_backend`  | on      | Native PipeWire audio sink.                                                                |
| `pulseaudio_backend`| on      | librespot PulseAudio fallback.                                                             |
| `mpris`             | on      | Control `ncspot` via dbus. See [Arch Wiki: MPRIS](https://wiki.archlinux.org/title/MPRIS). |
| `notify`            | on      | Send a notification to show what's playing.                                                |
| `share_clipboard`   | on      | Ability to copy the URL of a song/playlist/etc. to system clipboard (X11 + Wayland).       |

Sixel cover rendering and the crossterm backend are always built in. The old
`cover`, `crossterm_backend`, and `share_selection` features were removed.

Consult [Cargo.toml](/Cargo.toml) for the full list of supported features.
