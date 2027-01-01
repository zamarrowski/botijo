use std::sync::Arc;

use botijo::{GestureSpec, Options, Portrait, Rgb};
use egui::{
    Color32, ColorImage, Context, Id, IdMap, Plugin, RawInput, Rect, Response, TextureHandle,
    TextureOptions, Ui, ViewportId, pos2,
};

use crate::place::{MARGIN, Place};

/// After a hiccup, a bot goes on from where it was instead of jumping ahead.
const LONGEST_FRAME: f64 = 0.1;
/// What a gesture needs to take hold of a bot that nobody has seen yet.
const HEAD_START: f64 = 0.1;
const WHOLE: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

/// Every bot in the ui, by the id of its widget. egui keeps it from one frame
/// to the next.
#[derive(Default)]
pub(crate) struct Stage {
    parts: IdMap<Part>,
}

/// What is left of a widget until the next frame.
struct Part {
    /// The window it was in, and when.
    window: ViewportId,
    pass: u64,
    was_seen: bool,
    actor: Option<Actor>,
}

impl Stage {
    /// Makes room for a widget, or finds the one it had in the last frame.
    fn part(&mut self, ctx: &Context, id: Id) -> &mut Part {
        let (window, pass) = (ctx.viewport_id(), ctx.cumulative_pass_nr());
        let part =
            self.parts.entry(id).or_insert(Part { window, pass, was_seen: false, actor: None });

        part.window = window;
        part.pass = pass;
        part
    }

    /// The bot of a widget, on its way to what these options say. If this is
    /// the first time that it is seen, it comes to life and plays the gesture.
    pub(crate) fn show(
        &mut self,
        ctx: &Context,
        id: Id,
        options: Options,
        enter: Option<Arc<GestureSpec>>,
    ) -> &mut Actor {
        let part = self.part(ctx, id);
        let enter = enter.filter(|_| !part.was_seen);
        let actor = part.actor.get_or_insert_with(|| Actor::new(options.clone(), enter));

        part.was_seen = true;
        actor.update(options);
        actor
    }

    /// Forgets the bot of a widget that is out of sight, but not the widget.
    pub(crate) fn hide(&mut self, ctx: &Context, id: Id) {
        self.part(ctx, id).actor = None;
    }

    /// The bot of a widget that only waits for the next pass to be seen, if it
    /// had one.
    pub(crate) fn keep(&mut self, ctx: &Context, id: Id) -> Option<&mut Actor> {
        self.part(ctx, id).actor.as_mut()
    }

    /// The bot of a widget, if it can be seen.
    pub(crate) fn actor(&mut self, id: Id) -> Option<&mut Actor> {
        self.parts.get_mut(&id)?.actor.as_mut()
    }
}

impl Plugin for Stage {
    fn debug_name(&self) -> &'static str {
        "botijo"
    }

    /// Before it draws a window again, forgets the widgets that were not there
    /// the last time and those of the windows that have been closed. Their
    /// textures go with them.
    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        let window = input.viewport_id;
        let passes = ctx.cumulative_pass_nr_for(window);

        self.parts.retain(|_, part| {
            if part.window == window {
                part.pass + 1 >= passes
            } else {
                input.viewports.contains_key(&part.window)
            }
        });
    }

    /// A pass that egui throws away does not count, so nobody is missed for not
    /// being there.
    fn on_end_pass(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx();

        if ctx.will_discard() {
            let (window, pass) = (ctx.viewport_id(), ctx.cumulative_pass_nr());
            let parts = self.parts.values_mut();

            parts.filter(|part| part.window == window).for_each(|part| part.pass = pass);
        }
    }
}

/// A bot on the screen, with what egui needs to paint it.
pub(crate) struct Actor {
    portrait: Portrait,
    texture: Option<TextureHandle>,
    /// When it last moved, while it is awake.
    clock: Option<f64>,
}

impl Actor {
    fn new(options: Options, enter: Option<Arc<GestureSpec>>) -> Self {
        let mut portrait = Portrait::new(options).margin(MARGIN.into());

        if let Some(gesture) = enter {
            portrait.bot_mut().play(gesture);
            portrait.advance(HEAD_START);
        }

        Self { portrait, texture: None, clock: None }
    }

    pub(crate) fn play(&mut self, gesture: impl Into<Arc<GestureSpec>>) {
        self.portrait.bot_mut().play(gesture);
    }

    fn update(&mut self, options: Options) {
        let bot = self.portrait.bot_mut();

        // Loudness never stops changing, and this way it costs nothing.
        bot.set_level(options.level);
        bot.update(options);
    }

    /// Tells it what the pointer does. If something covers the bot, it cannot
    /// feel it, but it still sees it go by.
    pub(crate) fn feel(&mut self, ui: &Ui, square: Rect, response: &Response) {
        let (point, is_pressed, is_released) = ui.input(|input| {
            let pointer = &input.pointer;

            (pointer.interact_pos(), pointer.primary_pressed(), pointer.primary_released())
        });
        let to_layer = ui.ctx().layer_transform_from_global(ui.layer_id()).unwrap_or_default();
        let is_free = response.contains_pointer() && response.enabled();
        let point = point
            .map(|point| to_layer * point)
            .filter(|point| is_free || !square.contains(*point))
            .map(|point| (point - square.min).into())
            .map(|[x, y]: [f32; 2]| [x.into(), y.into()]);
        let bot = self.portrait.bot_mut();

        bot.set_pointer(point);

        if is_pressed {
            bot.press();
        }

        if is_released {
            bot.release();
        }
    }

    /// Lives until now. Returns whether it has anything left to do.
    pub(crate) fn advance(&mut self, now: f64) -> bool {
        let seconds = self.clock.map_or(0.0, |then| (now - then).clamp(0.0, LONGEST_FRAME));
        let goes_on = self.portrait.advance(seconds);

        self.clock = goes_on.then_some(now);
        goes_on
    }

    pub(crate) fn paint(&mut self, ui: &Ui, place: Place) {
        let [red, green, blue, _] = ui.visuals().text_color().to_srgba_unmultiplied();

        self.portrait.set_text_color(Rgb(red, green, blue));

        if let Some(picture) = self.portrait.paint(place.size) {
            let size = [picture.side() as usize; 2];
            let image = ColorImage::from_rgba_premultiplied(size, picture.premultiplied());

            match &mut self.texture {
                Some(texture) if texture.resolution() == size => {
                    texture.set_partial([0, 0], image, TextureOptions::LINEAR);
                }
                Some(texture) => texture.set(image, TextureOptions::LINEAR),
                None => {
                    let texture = ui.ctx().load_texture("botijo", image, TextureOptions::LINEAR);

                    self.texture = Some(texture);
                }
            }
        }

        if let Some(texture) = &self.texture {
            let frame = place.frame(self.portrait.picture());

            ui.painter().image(texture.id(), frame, WHOLE, Color32::WHITE);
        }
    }
}
