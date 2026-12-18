// Hidra: central de periféricos Logitech no Linux, falando HID++ direto com o hardware.

mod audio;
mod config;
mod device_art;
mod gui;
mod hidpp;
mod icons;
mod macros;
mod theme;
mod worker;

use std::sync::{Arc, Mutex, mpsc};

fn main() -> eframe::Result {
    if std::env::args().any(|a| a == "--probe") {
        worker::probe();
        return Ok(());
    }

    let (worker_tx, worker_rx) = mpsc::channel();
    let shared = Arc::new(Mutex::new(worker::Shared::default()));
    worker::spawn(worker_rx, shared.clone());

    let (macro_tx, macro_rx) = mpsc::channel();
    let macro_shared = Arc::new(Mutex::new(macros::MacroState::default()));
    macros::spawn(macro_rx, macro_shared.clone());

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1040.0, 700.0])
            .with_title("Hidra"),
        ..Default::default()
    };
    eframe::run_native(
        "Hidra",
        options,
        Box::new(move |cc| {
            Ok(Box::new(gui::HidraApp::new(
                cc,
                shared,
                worker_tx,
                macro_shared,
                macro_tx,
            )))
        }),
    )
}
