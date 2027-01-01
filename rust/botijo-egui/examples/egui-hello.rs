//! The shortest app with a bot. It looks at the pointer and spins when you
//! click on it.
//!
//! ```sh
//! cargo run --release -p botijo-egui --example egui-hello
//! ```

use botijo_egui::{Botijo, Gesture, ResponseExt as _};
use eframe::{
    NativeOptions,
    egui::{CentralPanel, Rect, Vec2},
};

fn main() -> eframe::Result {
    eframe::run_ui_native("Hello, ada", NativeOptions::default(), |ui, _| {
        CentralPanel::default().show(ui, |ui| {
            let place = Rect::from_center_size(ui.max_rect().center(), Vec2::splat(240.0));
            let ada = ui.put(place, Botijo::new("ada").size(240.0).follow(true).interactive(true));

            if ada.clicked() {
                ada.play(Gesture::Spin);
            }
        });
    })
}
