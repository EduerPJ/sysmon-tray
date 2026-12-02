mod metrics;
mod tray;

use ksni::blocking::TrayMethods;
use std::process::ExitCode;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

const INTERVAL: Duration = Duration::from_secs(2);
/// Espera corta inicial para tener un primer delta de CPU sin aguardar 2 s.
const FIRST_SAMPLE: Duration = Duration::from_millis(300);

fn main() -> ExitCode {
    let (quit_tx, quit_rx) = mpsc::channel();
    let mut sampler = metrics::Sampler::new();

    // assume_sni_available: al arrancar con la sesión, la extensión de
    // AppIndicator puede no estar lista todavía; se espera en vez de fallar.
    let handle = match tray::SysmonTray::new(quit_tx)
        .assume_sni_available(true)
        .spawn()
    {
        Ok(handle) => handle,
        Err(err) => {
            eprintln!("sysmon-tray: no se pudo registrar el icono en D-Bus: {err}");
            return ExitCode::FAILURE;
        }
    };

    let mut wait = FIRST_SAMPLE;
    // Solo el timeout continúa: un mensaje es "Salir" y la desconexión es el fin del servicio.
    while let Err(RecvTimeoutError::Timeout) = quit_rx.recv_timeout(wait) {
        wait = INTERVAL;
        let text = sampler.sample().to_string();
        if handle.update(|t| t.set(text)).is_none() {
            break;
        }
    }

    handle.shutdown().wait();
    ExitCode::SUCCESS
}
