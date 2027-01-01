use std::sync::Arc;

use botijo::GestureSpec;
use egui::Response;

use crate::stage::Stage;

/// What you can ask of a bot that is already in the ui, through the
/// [`Response`] of its widget.
pub trait ResponseExt {
    /// Plays a one-off gesture on top of what the bot is doing. It is a
    /// [`Gesture`](crate::Gesture) or a [`GestureSpec`] of your own.
    ///
    /// ```
    /// # egui::__run_test_ui(|ui| {
    /// use botijo_egui::{Botijo, Gesture, ResponseExt as _};
    ///
    /// let ada = ui.add(Botijo::new("ada"));
    ///
    /// if ui.button("Say yes").clicked() {
    ///     ada.play(Gesture::Nod);
    /// }
    /// # });
    /// ```
    ///
    /// Nothing happens if the bot is out of sight, or if it is not a bot.
    fn play(&self, gesture: impl Into<Arc<GestureSpec>>);
}

impl ResponseExt for Response {
    fn play(&self, gesture: impl Into<Arc<GestureSpec>>) {
        let Some(stage) = self.ctx.plugin_opt::<Stage>() else { return };

        if let Some(actor) = stage.lock().actor(self.id) {
            actor.play(gesture);
        }

        self.ctx.request_repaint();
    }
}
