# sysmon-tray

**A tiny CPU and RAM usage indicator for the GNOME and Linux Mint Cinnamon panel, written in Rust.**

[![CI](https://github.com/EduerPJ/sysmon-tray/actions/workflows/ci.yml/badge.svg)](https://github.com/EduerPJ/sysmon-tray/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/sysmon-tray.svg)](https://crates.io/crates/sysmon-tray)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

![sysmon-tray showing "CPU 4% · RAM 44%" in the GNOME top bar](docs/screenshot.png)

On Linux Mint Cinnamon:

![sysmon-tray showing "CPU 4% · RAM 26%" in the Cinnamon panel](docs/screenshot-cinnamon.png)

*Leer en [español](README.es.md).*

`sysmon-tray` puts one line of plain text in your panel, `CPU 12% · RAM 43%`, and nothing else. No graphs, no settings window, no GTK. It is a system tray application, not a GNOME Shell extension or a Cinnamon applet, so it does not break when the desktop is upgraded. It picks the right tray protocol by itself: AppIndicator / StatusNotifierItem on GNOME, the native XApp status icon on Cinnamon.

## Why sysmon-tray

**Simple.** Two numbers, always visible, updated every 2 seconds. Nothing to configure, nothing to learn. Install it and forget it is there.

**Light.** About 4 MB of RAM and no measurable CPU, in a single 2.3 MB binary. A monitor should not show up in its own readings.

**Safe.** It runs as your user and never asks for root. It makes no network connections, writes no files and collects nothing. All it does is read two world-readable files, `/proc/stat` and `/proc/meminfo`. The code is about 300 lines of Rust with `#![forbid(unsafe_code)]`, short enough to audit over a coffee.

**Sturdy.** GNOME Shell extensions tend to break on every Shell upgrade. This is a regular tray application speaking a stable D-Bus protocol, so it keeps working. If `/proc` ever cannot be read it shows `--` instead of crashing.

**Practical.** One `.deb` or one binary, it starts with your session, and it works on both Wayland and X11.

## Requirements

- **GNOME:** GNOME Shell with the **AppIndicator and KStatusNotifierItem Support** extension enabled.
  - Ubuntu ships it enabled by default (`ubuntu-appindicators@ubuntu.com`).
  - Fedora, Debian, Arch and others: install `gnome-shell-extension-appindicator` or get it from [extensions.gnome.org](https://extensions.gnome.org/extension/615/appindicator-support/).
- **Linux Mint Cinnamon:** nothing extra. The default **System Tray** (`xapp-status`) applet is enough, and it is on the panel out of the box.

Tested on Ubuntu 26.04 with GNOME Shell 50.1 and on Linux Mint 22.3 with Cinnamon.

## Install

### Debian / Ubuntu (.deb)

Download the `.deb` from the [latest release](https://github.com/EduerPJ/sysmon-tray/releases/latest) and install it:

```sh
sudo apt install ./sysmon-tray_*_amd64.deb
```

The package installs the binary to `/usr/bin/sysmon-tray` and an autostart entry to `/etc/xdg/autostart/`, so the indicator starts on your next login. To start it right away, run `sysmon-tray &`.

### Any distro (prebuilt binary)

Download `sysmon-tray-*-x86_64-linux.tar.gz` from the [latest release](https://github.com/EduerPJ/sysmon-tray/releases/latest):

```sh
tar xzf sysmon-tray-*-x86_64-linux.tar.gz
cd sysmon-tray-*-x86_64-linux
install -Dm755 sysmon-tray ~/.local/bin/sysmon-tray
install -Dm644 sysmon-tray.desktop ~/.config/autostart/sysmon-tray.desktop
```

The autostart entry runs `sysmon-tray` from your `PATH`; make sure `~/.local/bin` is on it. The binary needs glibc 2.34 or newer.

### From crates.io (Cargo)

Requires Rust 1.80 or newer and a C linker (`gcc`).

```sh
cargo install sysmon-tray
```

## Usage

Run `sysmon-tray`. On GNOME, right-click the text (or left-click, depending on the extension) and choose **Quit** to stop it. On Cinnamon there is no menu: stop it with `pkill sysmon-tray`. There are no options and no configuration file.

## How it works

| Metric | Source | Formula |
| --- | --- | --- |
| CPU | `/proc/stat`, aggregate `cpu` line | busy time / total time between two readings 2 s apart; `idle` and `iowait` count as idle |
| RAM | `/proc/meminfo` | `(MemTotal - MemAvailable) / MemTotal` |

The backend is chosen from `XDG_CURRENT_DESKTOP`.

- **GNOME (and anything else):** the text is published as the `XAyatanaLabel` property of a StatusNotifierItem, which the AppIndicator extension draws next to the icon in the panel font. It is not rendered into the icon because the extension fits every icon pixmap into a panel-height square, which makes text unreadable. The icon itself is a single transparent pixel: if no icon is published, the extension shows a placeholder.
- **Cinnamon:** the text is published as the `Label` property of an XApp status icon (`org.x.StatusIcon`), which the `xapp-status` applet draws. Cinnamon's StatusNotifierItem bridge does not forward `XAyatanaLabel`, so this is spoken directly over D-Bus.

## Limitations

- **GNOME and Cinnamon only.** `XAyatanaLabel` is a non-standard property. Trays that ignore it, such as KDE Plasma, show an empty item. MATE and Xfce also speak the XApp protocol but are untested and not selected automatically.
- **A small gap** may remain to the left of the text, where the tray reserves the icon slot.
- **Left-click behaviour** is decided by the extension or applet, which may open the menu.
- **No Quit entry on Cinnamon.** Use `pkill sysmon-tray`.
- **Not configurable.** The interval and the format are compile-time constants in `src/main.rs` and `src/metrics.rs`.
- **x86-64 release builds only.** Other architectures need to build from source.

## Alternatives

If you want graphs, temperatures, network speed or per-core data, use a GNOME Shell extension or Cinnamon applet such as [Vitals](https://extensions.gnome.org/extension/1460/vitals/) or [System Monitor](https://extensions.gnome.org/extension/6807/system-monitor/). `sysmon-tray` is for people who want two numbers and nothing that depends on the Shell version.

## Development

```sh
cargo build --release
cargo test
cargo deb        # builds the .deb, needs `cargo install cargo-deb`
```

| File | Contents |
| --- | --- |
| `src/metrics.rs` | `/proc` parsing, percentage maths and unit tests |
| `src/tray.rs` | StatusNotifierItem backend (`ksni::Tray`), used on GNOME |
| `src/xapp.rs` | XApp status icon backend (`org.x.StatusIcon` over `zbus`), used on Cinnamon |
| `src/main.rs` | Backend selection and sampling loop |
| `packaging/` | Autostart desktop entry |

Pushing a `v*` tag builds the `.deb` and the tarball and publishes a GitHub release.

Issues and pull requests are welcome.

## License

[MIT](LICENSE)
