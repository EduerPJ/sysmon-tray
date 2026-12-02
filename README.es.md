# sysmon-tray

**Un indicador mínimo de uso de CPU y RAM para la barra superior de GNOME, escrito en Rust.**

![sysmon-tray mostrando "CPU 4% · RAM 44%" en la barra superior de GNOME](docs/screenshot.png)

*Read in [English](README.md).*

`sysmon-tray` pone una línea de texto en el panel, `CPU 12% · RAM 43%`, y nada más. Sin gráficas, sin ventana de ajustes, sin GTK. Es una aplicación de bandeja (AppIndicator / StatusNotifierItem), no una extensión de GNOME Shell, así que no se rompe al actualizar la Shell.

- Usa unos 4 MB de RAM y una CPU inapreciable.
- Un único binario de 2,3 MB, con D-Bus en Rust puro mediante [`ksni`](https://crates.io/crates/ksni).
- Lee `/proc/stat` y `/proc/meminfo` directamente; se actualiza cada 2 segundos.
- Funciona en Wayland y X11.
- Muestra `--` en lugar de fallar si no se puede leer `/proc`.

## Requisitos

- Linux con GNOME Shell y la extensión **AppIndicator and KStatusNotifierItem Support** activa.
  - Ubuntu la trae activada (`ubuntu-appindicators@ubuntu.com`).
  - Fedora, Debian, Arch y otras: instala `gnome-shell-extension-appindicator` o descárgala de [extensions.gnome.org](https://extensions.gnome.org/extension/615/appindicator-support/).

Probado en Ubuntu 26.04 con GNOME Shell 50.1.

## Instalación

### Debian / Ubuntu (.deb)

Descarga el `.deb` de la [última versión](https://github.com/EduerPJ/sysmon-tray/releases/latest) e instálalo:

```sh
sudo apt install ./sysmon-tray_*_amd64.deb
```

El paquete instala el binario en `/usr/bin/sysmon-tray` y una entrada de arranque automático en `/etc/xdg/autostart/`, así que el indicador aparece en tu próximo inicio de sesión. Para lanzarlo ya, ejecuta `sysmon-tray &`.

### Cualquier distribución (binario precompilado)

Descarga `sysmon-tray-*-x86_64-linux.tar.gz` de la [última versión](https://github.com/EduerPJ/sysmon-tray/releases/latest):

```sh
tar xzf sysmon-tray-*-x86_64-linux.tar.gz
cd sysmon-tray-*-x86_64-linux
install -Dm755 sysmon-tray ~/.local/bin/sysmon-tray
install -Dm644 sysmon-tray.desktop ~/.config/autostart/sysmon-tray.desktop
```

La entrada de arranque ejecuta `sysmon-tray` desde el `PATH`; comprueba que `~/.local/bin` esté en él. El binario necesita glibc 2.35 o superior.

### Desde el código (Cargo)

Requiere Rust 1.80 o superior y un enlazador de C (`gcc`).

```sh
cargo install --git https://github.com/EduerPJ/sysmon-tray
```

## Uso

Ejecuta `sysmon-tray`. Haz clic derecho sobre el texto (o izquierdo, según la extensión) y elige **Salir** para detenerlo. No tiene opciones ni archivo de configuración.

## Cómo funciona

| Métrica | Fuente | Fórmula |
| --- | --- | --- |
| CPU | `/proc/stat`, línea agregada `cpu` | tiempo ocupado / tiempo total entre dos lecturas separadas 2 s; `idle` e `iowait` cuentan como reposo |
| RAM | `/proc/meminfo` | `(MemTotal - MemAvailable) / MemTotal` |

El texto se publica en la propiedad `XAyatanaLabel` del elemento de bandeja, que la extensión dibuja junto al icono con la fuente del panel. No va dentro del icono porque la extensión encaja cualquier pixmap en un cuadrado del alto del panel y el texto queda ilegible. El icono es un único píxel transparente: si no se publica ninguno, la extensión muestra uno de reserva.

## Limitaciones

- **En la práctica, solo GNOME.** `XAyatanaLabel` no es estándar. Las bandejas que la ignoran, como KDE Plasma, muestran un elemento vacío.
- **Queda un pequeño hueco** a la izquierda del texto, donde la extensión reserva la casilla del icono.
- **El clic izquierdo** lo decide la extensión, que puede abrir el menú.
- **No es configurable.** El intervalo y el formato son constantes en `src/main.rs` y `src/metrics.rs`.
- **Solo hay binarios x86-64.** Otras arquitecturas deben compilar desde el código.

## Alternativas

Si quieres gráficas, temperaturas, red o datos por núcleo, usa una extensión de GNOME Shell como [Vitals](https://extensions.gnome.org/extension/1460/vitals/) o [System Monitor](https://extensions.gnome.org/extension/6807/system-monitor/). `sysmon-tray` es para quien quiere dos números y nada que dependa de la versión de la Shell.

## Desarrollo

```sh
cargo build --release
cargo test
cargo deb        # genera el .deb, requiere `cargo install cargo-deb`
```

Al subir una etiqueta `v*` se generan el `.deb` y el tarball y se publica una versión en GitHub.

Se aceptan issues y pull requests.

## Licencia

[MIT](LICENSE)
