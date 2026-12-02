#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use app::FRenamerApp;

pub mod app;
pub mod fsystem;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_resizable(false)
            .with_fullscreen(false)
            .with_inner_size([320.0, 240.0]),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "FRenamer by VKohai",
        options,
        Box::new(|_| Ok(Box::<FRenamerApp>::default())),
    )
}
