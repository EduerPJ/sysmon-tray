//! Elemento StatusNotifierItem: etiqueta de texto y un menú con "Salir".
//!
//! El texto va en la etiqueta `XAyatanaLabel`, que la extensión de AppIndicator
//! dibuja junto al icono con la fuente del panel. No se puede poner dentro del
//! icono: la extensión encaja cualquier pixmap en un cuadrado del alto del panel.

use ksni::menu::StandardItem;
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

impl ksni::Tray for SysmonTray {
    // `activate` y `secondary_activate` conservan su implementación por
    // defecto (vacía): el clic no hace nada por parte de la aplicación.

    fn id(&self) -> String {
        env!("CARGO_PKG_NAME").into()
    }

    fn title(&self) -> String {
        self.text.clone()
    }

    // Sin icono visible: un píxel transparente. Si no se publica ninguno, la
    // extensión dibuja su icono de reserva ("image-loading-symbolic").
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

    // Texto más ancho posible, para que el panel no "baile" al cambiar los dígitos.
    fn x_ayatana_label_guide(&self) -> String {
        "CPU 100% · RAM 100%".into()
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![StandardItem {
            label: "Salir".into(),
            icon_name: "application-exit".into(),
            activate: Box::new(|this: &mut Self| {
                // Si el receptor ya no existe, main está saliendo: nada que hacer.
                let _ = this.quit.send(());
            }),
            ..Default::default()
        }
        .into()]
    }
}
