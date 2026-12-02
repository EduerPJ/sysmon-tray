#![forbid(unsafe_code)]

mod metrics;
mod tray;

use ksni::blocking::TrayMethods;
use std::process::ExitCode;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

const INTERVAL: Duration = Duration::from_secs(2);
/// Short initial wait so the first CPU delta shows up without waiting 2 s.
const FIRST_SAMPLE: Duration = Duration::from_millis(300);

fn main() -> ExitCode {
    let (quit_tx, quit_rx) = mpsc::channel();
    let mut sampler = metrics::Sampler::new();

    // assume_sni_available: when autostarted with the session, the AppIndicator
    // extension may not be ready yet; wait for it instead of failing.
    let handle = match tray::SysmonTray::new(quit_tx)
        .assume_sni_available(true)
        .spawn()
    {
        Ok(handle) => handle,
        Err(err) => {
            eprintln!("sysmon-tray: could not register the tray item on D-Bus: {err}");
            return ExitCode::FAILURE;
        }
    };

    let mut wait = FIRST_SAMPLE;
    // Only a timeout keeps looping: a message means "Quit", a disconnect means the service ended.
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
