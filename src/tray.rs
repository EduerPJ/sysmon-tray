//! StatusNotifierItem: a text label plus a menu with a single "Quit" entry.
//!
//! The text is published as the `XAyatanaLabel` property, which the AppIndicator
//! extension draws next to the icon using the panel font. It cannot live inside
//! the icon: the extension fits every pixmap into a panel-height square.

use ksni::menu::StandardItem;
use std::env;
use std::sync::mpsc::Sender;

pub struct SysmonTray {
    text: String,
    quit: Sender<()>,
}

impl SysmonTray {
    pub fn new(quit: Sender<()>) -> Self {
        Self {
            text: "CPU -- · RAM --".to_string(),
            quit,
        }
    }

    pub fn set(&mut self, text: String) {
        self.text = text;
    }
}

/// Menu label for the given locale (e.g. `es_CO.UTF-8`): Spanish or English.
fn quit_label(locale: &str) -> &'static str {
    if locale.starts_with("es") {
        "Salir"
    } else {
        "Quit"
    }
}

/// First non-empty of LC_ALL, LC_MESSAGES, LANG, as gettext would resolve it.
fn current_locale() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| env::var(name).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default()
}

impl ksni::Tray for SysmonTray {
    // `activate` and `secondary_activate` keep their default (empty)
    // implementation: clicking does nothing on the application side.

    fn id(&self) -> String {
        env!("CARGO_PKG_NAME").into()
    }

    fn title(&self) -> String {
        self.text.clone()
    }

    // No visible icon: one transparent pixel. If no icon is published at all,
    // the extension draws its fallback icon ("image-loading-symbolic").
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![ksni::Icon {
            width: 1,
            height: 1,
            data: vec![0; 4],
        }]
    }

    fn x_ayatana_label(&self) -> String {
        self.text.clone()
    }

    // Widest possible text, so the panel does not jiggle as digits change.
    fn x_ayatana_label_guide(&self) -> String {
        "CPU 100% · RAM 100%".into()
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![StandardItem {
            label: quit_label(&current_locale()).into(),
            icon_name: "application-exit".into(),
            activate: Box::new(|this: &mut Self| {
                // If the receiver is gone, main is already exiting: nothing to do.
                let _ = this.quit.send(());
            }),
            ..Default::default()
        }
        .into()]
    }
}

#[cfg(test)]
mod tests {
    use super::quit_label;

    #[test]
    fn quit_label_follows_locale() {
        assert_eq!(quit_label("es_CO.UTF-8"), "Salir");
        assert_eq!(quit_label("es"), "Salir");
        assert_eq!(quit_label("en_US.UTF-8"), "Quit");
        assert_eq!(quit_label(""), "Quit");
    }
}
