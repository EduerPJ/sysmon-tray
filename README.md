# sysmon-tray

**A tiny CPU and RAM usage indicator for the GNOME top bar, written in Rust.**

[![CI](https://github.com/EduerPJ/sysmon-tray/actions/workflows/ci.yml/badge.svg)](https://github.com/EduerPJ/sysmon-tray/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/sysmon-tray.svg)](https://crates.io/crates/sysmon-tray)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

![sysmon-tray showing "CPU 4% · RAM 44%" in the GNOME top bar](docs/screenshot.png)

*Leer en [español](README.es.md).*

`sysmon-tray` puts one line of plain text in your panel, `CPU 12% · RAM 43%`, and nothing else. No graphs, no settings window, no GTK. It is a system tray (AppIndicator / StatusNotifierItem) application, not a GNOME Shell extension, so it does not break when GNOME Shell is upgraded.

## Why sysmon-tray

**Simple.** Two numbers, always visible, updated every 2 seconds. Nothing to configure, nothing to learn. Install it and forget it is there.

**Light.** About 4 MB of RAM and no measurable CPU, in a single 2.3 MB binary. A monitor should not show up in its own readings.

**Safe.** It runs as your user and never asks for root. It makes no network connections, writes no files and collects nothing. All it does is read two world-readable files, `/proc/stat` and `/proc/meminfo`. The code is about 300 lines of Rust with `#![forbid(unsafe_code)]`, short enough to audit over a coffee.

**Sturdy.** GNOME Shell extensions tend to break on every Shell upgrade. This is a regular tray application speaking a stable D-Bus protocol, so it keeps working. If `/proc` ever cannot be read it shows `--` instead of crashing.

**Practical.** One `.deb` or one binary, it starts with your session, and it works on both Wayland and X11.

## Requirements

- Linux with GNOME Shell and the **AppIndicator and KStatusNotifierItem Support** extension enabled.
  - Ubuntu ships it enabled by default (`ubuntu-appindicators@ubuntu.com`).
  - Fedora, Debian, Arch and others: install `gnome-shell-extension-appindicator` or get it from [extensions.gnome.org](https://extensions.gnome.org/extension/615/appindicator-support/).

Tested on Ubuntu 26.04 with GNOME Shell 50.1.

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

Run `sysmon-tray`. Right-click the text (or left-click, depending on the extension) and choose **Quit** to stop it. There are no options and no configuration file.

## How it works

| Metric | Source | Formula |
| --- | --- | --- |
| CPU | `/proc/stat`, aggregate `cpu` line | busy time / total time between two readings 2 s apart; `idle` and `iowait` count as idle |
| RAM | `/proc/meminfo` | `(MemTotal - MemAvailable) / MemTotal` |

The text is published as the `XAyatanaLabel` property of the tray item, which the AppIndicator extension draws next to the icon in the panel font. It is not rendered into the icon because the extension fits every icon pixmap into a panel-height square, which makes text unreadable. The icon itself is a single transparent pixel: if no icon is published, the extension shows a placeholder.

## Limitations

- **GNOME only in practice.** `XAyatanaLabel` is a non-standard property. Trays that ignore it, such as KDE Plasma, show an empty item.
- **A small gap** remains to the left of the text, where the extension reserves the icon slot.
- **Left-click behaviour** is decided by the extension, which may open the menu.
- **Not configurable.** The interval and the format are compile-time constants in `src/main.rs` and `src/metrics.rs`.
- **x86-64 release builds only.** Other architectures need to build from source.

## Alternatives

If you want graphs, temperatures, network speed or per-core data, use a GNOME Shell extension such as [Vitals](https://extensions.gnome.org/extension/1460/vitals/) or [System Monitor](https://extensions.gnome.org/extension/6807/system-monitor/). `sysmon-tray` is for people who want two numbers and nothing that depends on the Shell version.

## Development

```sh
cargo build --release
cargo test
cargo deb        # builds the .deb, needs `cargo install cargo-deb`
```

| File | Contents |
| --- | --- |
| `src/metrics.rs` | `/proc` parsing, percentage maths and unit tests |
| `src/tray.rs` | `ksni::Tray` implementation |
| `src/main.rs` | Sampling loop |
| `packaging/` | Autostart desktop entry |

Pushing a `v*` tag builds the `.deb` and the tarball and publishes a GitHub release.

Issues and pull requests are welcome.

## License

[MIT](LICENSE)
