# sysmon-tray

Indicador de bandeja para GNOME que muestra el uso de CPU y RAM como texto en la barra superior:

```
CPU 12% · RAM 43%
```

Escrito en Rust, sin GTK. Habla el protocolo StatusNotifierItem por D-Bus con la crate [`ksni`](https://crates.io/crates/ksni) y lee las métricas directamente de `/proc`.

## Requisitos

- GNOME Shell con la extensión **AppIndicator and KStatusNotifierItem Support** activa. En Ubuntu viene instalada como `ubuntu-appindicators@ubuntu.com`.
- Rust 1.80 o superior y un enlazador de C (`gcc`).

Probado en Ubuntu 26.04 con GNOME Shell 50.1.

## Instalación

```sh
git clone https://github.com/EduerPJ/sysmon-tray
cd sysmon-tray
cargo build --release
./target/release/sysmon-tray
```

Para instalarlo en `~/.cargo/bin`:

```sh
cargo install --path .
```

### Arranque automático

Crea `~/.config/autostart/sysmon-tray.desktop` con la ruta absoluta del binario:

```ini
[Desktop Entry]
Type=Application
Name=Sysmon Tray
Comment=CPU y RAM en la barra superior
Exec=/ruta/al/binario/sysmon-tray
Terminal=false
NoDisplay=true
X-GNOME-Autostart-enabled=true
X-GNOME-Autostart-Delay=3
```

## Cómo funciona

- **CPU**: porcentaje ocupado entre dos lecturas de la línea `cpu` de `/proc/stat`, separadas 2 segundos.
- **RAM**: `(MemTotal - MemAvailable) / MemTotal` de `/proc/meminfo`.
- Si `/proc` no se puede leer, muestra `--` en lugar de salir.
- El menú contextual solo tiene **Salir**. La aplicación no reacciona al clic.

El texto se publica en la propiedad `XAyatanaLabel`, que la extensión dibuja con la fuente del panel. No va dentro del icono porque la extensión encaja cualquier pixmap en un cuadrado del alto del panel, y el texto queda ilegible. El icono es un píxel transparente: si no se publica ninguno, la extensión muestra uno de reserva.

## Limitaciones

- Depende de `XAyatanaLabel`, una propiedad no estándar. En bandejas que no la soportan (por ejemplo KDE Plasma) no se verá el texto.
- La extensión reserva la casilla del icono, así que queda un pequeño hueco a la izquierda del texto.
- El comportamiento del clic izquierdo lo decide la extensión, que puede abrir el menú por su cuenta.

## Desarrollo

```sh
cargo test
```

| Archivo | Contenido |
| --- | --- |
| `src/metrics.rs` | Lectura de `/proc`, cálculo de porcentajes y tests |
| `src/tray.rs` | Implementación de `ksni::Tray` |
| `src/main.rs` | Bucle principal |

## Licencia

[MIT](LICENSE)
