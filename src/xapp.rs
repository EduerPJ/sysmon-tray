//! XApp status icon (`org.x.StatusIcon`): a text label and nothing else.
//!
//! Cinnamon's `xapp-status` applet does not draw `XAyatanaLabel`, and the
//! `xapp-sn-watcher` bridge does not forward it. The native XApp protocol does
//! have a `Label` property, so on Cinnamon we speak that protocol directly, the
//! same way libxapp's `XAppStatusIcon` does: own `org.x.StatusIcon.<app>`, serve
//! an ObjectManager at `/org/x/StatusIcon` and the icon at `/org/x/StatusIcon/Icon`.

use zbus::blocking::{connection, Connection};
use zbus::fdo::ObjectManager;
use zbus::{block_on, interface};

/// Bus name: exactly four dot-separated parts, as the XApp monitor requires.
const BUS_NAME: &str = "org.x.StatusIcon.sysmon_tray";
const OBJECT_MANAGER_PATH: &str = "/org/x/StatusIcon";
const ICON_PATH: &str = "/org/x/StatusIcon/Icon";

struct StatusIcon {
    label: String,
    icon_size: i32,
}

// Read-only protocol surface. Clicks and scrolling are ignored on purpose.
#[interface(name = "org.x.StatusIcon")]
impl StatusIcon {
    fn button_press(&self, _x: i32, _y: i32, _button: u32, _time: u32, _panel_position: i32) {}

    fn button_release(&self, _x: i32, _y: i32, _button: u32, _time: u32, _panel_position: i32) {}

    fn scroll(&self, _delta: i32, _orientation: i32, _time: u32) {}

    #[zbus(property)]
    fn name(&self) -> String {
        env!("CARGO_PKG_NAME").into()
    }

    // No icon: only the label is drawn.
    #[zbus(property)]
    fn icon_name(&self) -> String {
        String::new()
    }

    #[zbus(property)]
    fn tooltip_text(&self) -> String {
        self.label.clone()
    }

    #[zbus(property)]
    fn label(&self) -> String {
        self.label.clone()
    }

    #[zbus(property)]
    fn visible(&self) -> bool {
        true
    }

    // The applet reports the panel's icon size here; we have no use for it.
    #[zbus(property)]
    fn icon_size(&self) -> i32 {
        self.icon_size
    }

    #[zbus(property)]
    fn set_icon_size(&mut self, size: i32) {
        self.icon_size = size;
    }

    #[zbus(property)]
    fn primary_menu_is_open(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn secondary_menu_is_open(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn metadata(&self) -> String {
        String::new()
    }
}

pub struct XappIndicator {
    connection: Connection,
}

impl XappIndicator {
    pub fn spawn(initial: &str) -> zbus::Result<Self> {
        let icon = StatusIcon {
            label: initial.to_string(),
            icon_size: 0,
        };
        let connection = connection::Builder::session()?
            .name(BUS_NAME)?
            .serve_at(OBJECT_MANAGER_PATH, ObjectManager)?
            .serve_at(ICON_PATH, icon)?
            .build()?;
        Ok(Self { connection })
    }

    /// Publishes new text. Returns false once the bus connection is unusable.
    pub fn update(&self, text: &str) -> bool {
        let result = self
            .connection
            .object_server()
            .interface::<_, StatusIcon>(ICON_PATH)
            .and_then(|iface| {
                let mut icon = iface.get_mut();
                icon.label = text.to_string();
                let emitter = iface.signal_emitter();
                block_on(async {
                    icon.label_changed(emitter).await?;
                    icon.tooltip_text_changed(emitter).await
                })
            });
        result.is_ok()
    }
}
