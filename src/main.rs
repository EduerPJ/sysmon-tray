#![forbid(unsafe_code)]

mod metrics;
mod tray;
mod xapp;

use ksni::blocking::{Handle, TrayMethods};
use std::env;
use std::process::ExitCode;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

const INTERVAL: Duration = Duration::from_secs(2);
/// Short initial wait so the first CPU delta shows up without waiting 2 s.
const FIRST_SAMPLE: Duration = Duration::from_millis(300);
const INITIAL_TEXT: &str = "CPU -- · RAM --";

/// Where the text is published: a StatusNotifierItem (GNOME's AppIndicator
/// extension) or a native XApp status icon (Cinnamon).
enum Indicator {
    Sni(Handle<tray::SysmonTray>),
    /// Holds the quit sender: XApp has no menu, so nothing ever sends on it,
    /// but dropping it would look like "service ended" to the main loop.
    Xapp(xapp::XappIndicator, #[allow(dead_code)] Sender<()>),
}

impl Indicator {
    fn spawn(desktop: &str, quit: Sender<()>) -> Result<Self, String> {
        if is_cinnamon(desktop) {
            return xapp::XappIndicator::spawn(INITIAL_TEXT)
                .map(|icon| Self::Xapp(icon, quit))
                .map_err(|err| err.to_string());
        }
        // assume_sni_available: when autostarted with the session, the AppIndicator
        // extension may not be ready yet; wait for it instead of failing.
        tray::SysmonTray::new(quit, INITIAL_TEXT)
            .assume_sni_available(true)
            .spawn()
            .map(Self::Sni)
            .map_err(|err| err.to_string())
    }

    /// Returns false when the indicator is gone and the loop should stop.
    fn update(&self, text: String) -> bool {
        match self {
            Self::Sni(handle) => handle.update(|t| t.set(text)).is_some(),
            Self::Xapp(icon, _) => icon.update(&text),
        }
    }

    fn shutdown(self) {
        if let Self::Sni(handle) = self {
            handle.shutdown().wait();
        }
    }
}

/// `XDG_CURRENT_DESKTOP` is a colon-separated list, e.g. `X-Cinnamon` or `ubuntu:GNOME`.
fn is_cinnamon(desktop: &str) -> bool {
    desktop.split(':').any(|name| {
        name.eq_ignore_ascii_case("X-Cinnamon") || name.eq_ignore_ascii_case("Cinnamon")
    })
}

fn main() -> ExitCode {
    let (quit_tx, quit_rx) = mpsc::channel();
    let mut sampler = metrics::Sampler::new();
    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();

    let indicator = match Indicator::spawn(&desktop, quit_tx) {
        Ok(indicator) => indicator,
        Err(err) => {
            eprintln!("sysmon-tray: could not register the tray item on D-Bus: {err}");
            return ExitCode::FAILURE;
        }
    };

    let mut wait = FIRST_SAMPLE;
    // Only a timeout keeps looping: a message means "Quit", a disconnect means the service ended.
    while let Err(RecvTimeoutError::Timeout) = quit_rx.recv_timeout(wait) {
        wait = INTERVAL;
        if !indicator.update(sampler.sample().to_string()) {
            break;
        }
    }

    indicator.shutdown();
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::is_cinnamon;

    #[test]
    fn detects_cinnamon_in_desktop_list() {
        assert!(is_cinnamon("X-Cinnamon"));
        assert!(is_cinnamon("Cinnamon"));
        assert!(is_cinnamon("ubuntu:X-Cinnamon"));
    }

    #[test]
    fn other_desktops_use_the_sni_backend() {
        assert!(!is_cinnamon(""));
        assert!(!is_cinnamon("ubuntu:GNOME"));
        assert!(!is_cinnamon("KDE"));
    }
}
