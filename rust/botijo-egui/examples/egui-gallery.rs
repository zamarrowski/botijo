//! Every state, finish, shape, colour and gesture, to click on.
//!
//! ```sh
//! cargo run --release -p botijo-egui --example egui-gallery
//! ```

use botijo_egui::{
    Animate, Botijo, Color, Finish, Gesture, ResponseExt as _, Rgb, Shape, State, botijo::traits_of,
};
use eframe::egui::{
    self, Align, Align2, Button, CentralPanel, Color32, CornerRadius, FontId, Frame, Id, Layout,
    Margin, Panel, Rect, Response, RichText, ScrollArea, Sense, TextEdit, Theme, Ui, UiBuilder,
    Vec2, vec2,
};

const CREW: [&str; 6] = ["ada", "bob", "cleo", "dan", "eva", "fay"];
/// Nine of these fit in a row, as many as finishes.
const TILE: Vec2 = vec2(68.0, 80.0);

/// What has been chosen so far. A bot gets the rest from its name.
struct Gallery {
    name: String,
    state: State,
    finish: Finish,
    shape: Option<Shape>,
    color: Option<Color>,
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 760.0])
            .with_min_inner_size([760.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "botijo",
        options,
        Box::new(|context| {
            dress(&context.egui_ctx);
            Ok(Box::new(Gallery::of(CREW[0])))
        }),
    )
}

/// The colours of the page and of its text, by day and by night.
fn dress(ctx: &egui::Context) {
    let looks = [
        (Theme::Light, Color32::from_rgb(252, 251, 247), Color32::from_rgb(23, 23, 25)),
        (Theme::Dark, Color32::from_rgb(16, 16, 19), Color32::from_rgb(250, 249, 244)),
    ];

    for (theme, paper, ink) in looks {
        ctx.style_mut_of(theme, |style| {
            style.visuals.panel_fill = paper;
            style.visuals.override_text_color = Some(ink);
            style.spacing.item_spacing = vec2(6.0, 6.0);
        });
    }
}

/// The page, with some of another colour.
fn paper(ui: &Ui, other: Color32, share: f32) -> Color32 {
    ui.visuals().panel_fill.lerp_to_gamma(other, share)
}

/// Goes to another colour little by little.
fn fading(ui: &Ui, color: Color32) -> Color32 {
    let [red, green, blue] = [0, 1, 2].map(|channel| {
        let id = Id::unique(("tint", channel));

        ui.ctx().animate_value_with_time(id, color[channel].into(), 0.4) as u8
    });

    Color32::from_rgb(red, green, blue)
}

/// A bot to choose, with what it is called.
fn tile(ui: &mut Ui, bot: Botijo, name: &str, is_chosen: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(TILE, Sense::click());
    let is_hovered = response.hovered();
    let ink = ui.visuals().text_color();

    if is_chosen || is_hovered {
        let share = if is_chosen { 0.12 } else { 0.05 };

        ui.painter().rect_filled(rect, CornerRadius::same(18), paper(ui, ink, share));
    }

    let place = Rect::from_center_size(rect.center_top() + vec2(0.0, 34.0), vec2(48.0, 48.0));
    let animate = if is_hovered { Animate::Always } else { Animate::Hover };

    ui.new_child(UiBuilder::new().max_rect(place)).add(bot.size(48.0).animate(animate));
    ui.painter().text(
        rect.center_bottom() - vec2(0.0, 7.0),
        Align2::CENTER_BOTTOM,
        name,
        FontId::proportional(13.0),
        if is_chosen { ink } else { paper(ui, ink, 0.65) },
    );
    response
}

fn pill(ui: &mut Ui, text: impl Into<RichText>) -> Response {
    let fill = ui.visuals().panel_fill.gamma_multiply(0.7);

    ui.add(
        Button::new(text.into().size(15.0))
            .fill(fill)
            .corner_radius(CornerRadius::same(17))
            .min_size(vec2(64.0, 34.0)),
    )
}

/// Goes from day to night and back.
fn light_switch(ui: &mut Ui) {
    let (sign, other) = match ui.ctx().theme() {
        Theme::Light => ("🌙", Theme::Dark),
        Theme::Dark => ("☀", Theme::Light),
    };

    if pill(ui, sign).clicked() {
        ui.ctx().set_theme(other);
    }
}

/// Shows something for each value and returns the one that was clicked.
fn pick<T: Copy>(values: &[T], mut show: impl FnMut(T) -> Response) -> Option<T> {
    values
        .iter()
        .fold(None, |picked, value| if show(*value).clicked() { Some(*value) } else { picked })
}

/// A title with a tile for each value under it. Returns the one that was
/// clicked.
fn section<T: Copy>(
    ui: &mut Ui,
    title: &str,
    values: &[T],
    mut show: impl FnMut(&mut Ui, T) -> Response,
) -> Option<T> {
    ui.add_space(18.0);
    ui.label(RichText::new(title).size(22.0).strong());
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(2.0);
        pick(values, |value| show(ui, value))
    })
    .inner
}

/// Chooses what was clicked, or lets go of it if it was chosen already.
fn toggle<T: PartialEq>(chosen: &mut Option<T>, clicked: Option<T>) {
    if clicked.is_some() {
        *chosen = clicked.filter(|value| chosen.as_ref() != Some(value));
    }
}

impl Gallery {
    fn of(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            state: State::Idle,
            finish: Finish::Gloss,
            shape: None,
            color: None,
        }
    }

    fn bot(&self) -> Botijo {
        let mut bot = Botijo::new(self.name.as_str()).state(self.state).finish(self.finish);

        if let Some(shape) = self.shape {
            bot = bot.shape(shape);
        }

        if let Some(color) = self.color {
            bot = bot.color(color);
        }

        bot
    }

    /// The code that makes the same bot.
    fn code(&self) -> String {
        let Self { name, state, finish, shape, color } = self;
        let calls = [
            Some(format!("Botijo::new({name:?})")),
            (*state != State::Idle).then(|| format!(".state(State::{state:?})")),
            (*finish != Finish::Gloss).then(|| format!(".finish(Finish::{finish:?})")),
            shape.map(|shape| format!(".shape(Shape::{shape:?})")),
            color.map(|color| format!(".color(Color::{color:?})")),
        ];

        calls.into_iter().flatten().collect::<Vec<_>>().join("\n    ")
    }

    fn color(&self) -> Color32 {
        let Rgb(red, green, blue) = self.color.unwrap_or(traits_of(&self.name).color).rgb();

        Color32::from_rgb(red, green, blue)
    }

    /// The bot in large, its name and what it can do.
    fn stage(&mut self, ui: &mut Ui) {
        Panel::bottom("crew")
            .show_separator_line(false)
            .frame(Frame::NONE)
            .show(ui, |ui| self.crew(ui));
        ui.horizontal(|ui| {
            ui.set_min_height(34.0);
            ui.label(RichText::new("botijo").size(20.0).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), light_switch);
        });

        let bot = ui
            .vertical_centered(|ui| {
                let size = (ui.available_height() - 260.0).clamp(140.0, 300.0);

                ui.add_space(size * 0.1);
                ui.add(self.bot().size(size).follow(true).interactive(true).shadow(true))
            })
            .inner;

        if bot.clicked() {
            bot.play(Gesture::Spin);
        }

        ui.vertical_centered(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.name)
                    .font(FontId::proportional(48.0))
                    .align(Align2::CENTER_CENTER)
                    .frame(Frame::NONE)
                    .desired_width(f32::INFINITY),
            );
        });
        ui.add_space(8.0);
        self.gestures(ui, &bot);
    }

    fn gestures(&self, ui: &mut Ui, bot: &Response) {
        let gesture =
            ui.horizontal_wrapped(|ui| pick(Gesture::ALL, |gesture| pill(ui, gesture.name())));

        if let Some(gesture) = gesture.inner {
            bot.play(gesture);
        }

        ui.add_space(8.0);

        let code = self.code();
        let text = RichText::new(&code).monospace().size(13.0);

        if ui.add(egui::Label::new(text).sense(Sense::click())).clicked() {
            ui.ctx().copy_text(code);
            bot.play(Gesture::Nod);
        }
    }

    /// Some others, to start from.
    fn crew(&mut self, ui: &mut Ui) {
        let name = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            pick(&CREW, |name| ui.add(Botijo::new(name).size(44.0).follow(true).interactive(true)))
        });

        if let Some(name) = name.inner {
            *self = Self::of(name);
        }
    }

    fn choices(&mut self, ui: &mut Ui) {
        let like = self.bot();
        let calm = like.clone().state(State::Idle);
        let state = section(ui, "States", State::ALL, |ui, state| {
            tile(ui, like.clone().state(state), state.name(), state == self.state)
        });
        let finish = section(ui, "Finishes", Finish::ALL, |ui, finish| {
            tile(ui, calm.clone().finish(finish), finish.name(), finish == self.finish)
        });
        let shape = section(ui, "Shapes", Shape::ALL, |ui, shape| {
            tile(ui, calm.clone().shape(shape), shape.name(), Some(shape) == self.shape)
        });
        let color = section(ui, "Colours", Color::ALL, |ui, color| {
            tile(ui, calm.clone().color(color), color.name(), Some(color) == self.color)
        });

        self.state = state.unwrap_or(self.state);
        self.finish = finish.unwrap_or(self.finish);
        toggle(&mut self.shape, shape);
        toggle(&mut self.color, color);
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let tint = fading(ui, paper(ui, self.color(), 0.3));

        Panel::left("stage")
            .exact_size(400.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(tint).inner_margin(Margin::same(28)))
            .show(ui, |ui| self.stage(ui));

        let page = Frame::new()
            .fill(ui.visuals().panel_fill)
            .inner_margin(Margin { left: 24, ..Margin::ZERO });

        CentralPanel::default().frame(page).show(ui, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                self.choices(ui);
                ui.add_space(24.0);
            });
        });
    }
}
