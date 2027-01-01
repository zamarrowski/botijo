//! Everything a bot can be, to click on. The large one looks at the pointer.

use botijo_gpui::{
    Animate, BotijoView, Color, Finish, Gesture, Options, Shape, State, botijo, traits_of,
};
use gpui::{
    AnyElement, App, ClipboardItem, Context, Entity, FontWeight, Render, Rgba, SharedString,
    Stateful, TitlebarOptions, Window, WindowAppearance, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};
use gpui_platform::application;

const LARGE: f64 = 300.0;
const SMALL: f64 = 48.0;
const COLUMNS: u16 = 9;

/// What each state looks like, in the order of [`State::ALL`].
const CAPTIONS: [&str; 25] = [
    "Breathes, blinks and looks around.",
    "Perks up and pulses with your voice.",
    "Goes soft and stares into space.",
    "Follows each line across the page.",
    "Looks here, there and everywhere.",
    "Gets its head down and gets to work.",
    "Types away, line after line.",
    "Bounces with every syllable.",
    "Hops until you answer.",
    "Tilts its head, one eye half closed.",
    "Cheers, then keeps beaming.",
    "Slumps with crossed eyes.",
    "Looks both ways with a worried frown.",
    "Sinks and breathes slowly.",
    "Loses its colour.",
    "Sways from side to side.",
    "Bounces with stars in its eyes.",
    "Laughs with both eyes shut tight.",
    "Heart eyes, heartbeat included.",
    "Blushes, looks away and peeks back.",
    "Droops and looks down.",
    "Turns pale and trembles.",
    "Jumps with its eyes wide open.",
    "Turns red and fumes.",
    "Sees spirals.",
];

/// The colours of the window.
struct Theme {
    paper: Rgba,
    ink: Rgba,
    dim: Rgba,
    faint: Rgba,
}

impl Theme {
    fn of(is_dark: bool) -> Self {
        let [paper, ink, dim, faint] = if is_dark {
            [0x10_1013, 0xfa_f9f4, 0xa2_a2ab, 0x1d_1d22]
        } else {
            [0xfc_fbf7, 0x17_1719, 0x61_6164, 0xf2_f1ec]
        };

        Self { paper: rgb(paper), ink: rgb(ink), dim: rgb(dim), faint: rgb(faint) }
    }

    /// The background with some of another colour in it.
    fn tint(&self, color: Rgba) -> Rgba {
        let mix = |from: f32, to: f32| from + (to - from) * 0.28;
        let Rgba { r, g, b, a } = self.paper;

        Rgba { r: mix(r, color.r), g: mix(g, color.g), b: mix(b, color.b), a }
    }
}

/// What has been chosen so far.
#[derive(Clone, Copy)]
struct Look {
    state: State,
    shape: Shape,
    color: Color,
    finish: Finish,
}

impl Look {
    fn options(self, size: f64) -> Options {
        Options::new("ada")
            .state(self.state)
            .shape(self.shape)
            .color(self.color)
            .finish(self.finish)
            .size(size)
    }

    fn code(self) -> String {
        let Self { state, shape, color, finish } = self;

        format!(
            "botijo(\"ada\", Options::new(\"ada\")\n    .state(State::{state:?})\n    \
             .shape(Shape::{shape:?})\n    .color(Color::{color:?})\n    \
             .finish(Finish::{finish:?}))"
        )
    }
}

struct Gallery {
    look: Look,
    is_dark: bool,
    is_copied: bool,
    large: Entity<BotijoView>,
    gestures: Vec<(Gesture, Entity<BotijoView>)>,
}

impl Gallery {
    fn new(window: &Window, cx: &mut Context<Self>) -> Self {
        let traits = traits_of("ada");
        let look = Look {
            state: State::Happy,
            shape: traits.shape,
            color: traits.color,
            finish: Finish::default(),
        };
        let large = look.options(LARGE).follow(true).interactive(true);
        let small = look.options(SMALL).state(State::Idle).animate(Animate::Hover);

        Self {
            look,
            is_dark: matches!(
                window.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
            is_copied: false,
            large: cx.new(|cx| BotijoView::new(large, cx)),
            gestures: Gesture::ALL
                .iter()
                .map(|gesture| (*gesture, cx.new(|cx| BotijoView::new(small.clone(), cx))))
                .collect(),
        }
    }

    fn choose(&mut self, look: Look, cx: &mut Context<Self>) {
        self.look = look;
        self.is_copied = false;
        self.large.update(cx, |large, cx| {
            large.set_options(look.options(LARGE).follow(true).interactive(true), cx);
        });

        for (_, actor) in &self.gestures {
            let options = look.options(SMALL).state(State::Idle).animate(Animate::Hover);

            actor.update(cx, |actor, cx| actor.set_options(options, cx));
        }

        cx.notify();
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.look.code()));
        self.is_copied = true;
        cx.notify();
    }

    /// Something to click on, with a bot and its name.
    fn cell(&self, name: SharedString, is_chosen: bool, bot: AnyElement) -> Stateful<gpui::Div> {
        let theme = Theme::of(self.is_dark);
        let chosen = theme.tint(rgb_from(self.look.color));

        div()
            .id(name.clone())
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .pt(px(8.))
            .pb(px(6.))
            .rounded(px(16.))
            .cursor_pointer()
            .text_size(px(12.))
            .text_color(if is_chosen { theme.ink } else { theme.dim })
            .when(is_chosen, |cell| cell.bg(chosen).font_weight(FontWeight::SEMIBOLD))
            .when(!is_chosen, |cell| cell.hover(|style| style.bg(theme.faint)))
            .child(bot)
            .child(name)
    }

    /// The bots that show what there is to choose from, in the order that they
    /// come. Each one is what the large one would become.
    fn cells(&self, looks: Vec<(String, Look, bool)>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        looks
            .into_iter()
            .map(|(name, look, is_chosen)| {
                let options = look.options(SMALL).animate(Animate::Hover);
                let bot = botijo("bot", options).into_any_element();

                self.cell(name.into(), is_chosen, bot)
                    .on_click(cx.listener(move |gallery, _, _, cx| gallery.choose(look, cx)))
                    .into_any_element()
            })
            .collect()
    }

    fn states(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let now = self.look;
        let looks = State::ALL
            .iter()
            .map(|state| (state.to_string(), Look { state: *state, ..now }, *state == now.state));

        self.cells(looks.collect(), cx)
    }

    fn finishes(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let now = self.look;
        let looks = Finish::ALL.iter().map(|finish| {
            (finish.to_string(), Look { finish: *finish, ..now }, *finish == now.finish)
        });

        self.cells(looks.collect(), cx)
    }

    fn shapes(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let now = self.look;
        let looks = Shape::ALL
            .iter()
            .map(|shape| (shape.to_string(), Look { shape: *shape, ..now }, *shape == now.shape));

        self.cells(looks.collect(), cx)
    }

    /// Each one performs its own under the pointer. A click is for the large
    /// one.
    fn actors(&self) -> Vec<AnyElement> {
        self.gestures.iter().map(|(gesture, actor)| self.actor(*gesture, actor.clone())).collect()
    }

    fn actor(&self, gesture: Gesture, actor: Entity<BotijoView>) -> AnyElement {
        let (bot, large) = (actor.clone(), self.large.clone());

        self.cell(gesture.to_string().into(), false, actor.into_any_element())
            .on_hover(move |is_over, _, cx| {
                if *is_over {
                    bot.update(cx, |bot, cx| bot.play(gesture, cx));
                }
            })
            .on_click(move |_, _, cx| large.update(cx, |large, cx| large.play(gesture, cx)))
            .into_any_element()
    }

    fn colors(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = Theme::of(self.is_dark);

        Color::ALL
            .iter()
            .map(|color| {
                let look = Look { color: *color, ..self.look };
                let ring = if *color == self.look.color { theme.ink } else { theme.paper };

                div()
                    .id(SharedString::from(color.to_string()))
                    .size(px(36.))
                    .p(px(3.))
                    .rounded_full()
                    .border_2()
                    .border_color(ring)
                    .cursor_pointer()
                    .child(div().size_full().rounded_full().bg(rgb_from(*color)))
                    .on_click(cx.listener(move |gallery, _, _, cx| gallery.choose(look, cx)))
                    .into_any_element()
            })
            .collect()
    }

    fn stage(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(self.is_dark);
        let state = self.look.state;
        let moon = Options::new("moon")
            .shape(Shape::Circle)
            .color(if self.is_dark { Color::Lilac } else { Color::Honey })
            .state(if self.is_dark { State::Sleeping } else { State::Happy })
            .size(40.0)
            .interactive(true);

        div()
            .w(px(400.))
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .p(px(24.))
            .rounded(px(32.))
            .bg(theme.tint(rgb_from(self.look.color)))
            .child(div().w_full().flex().justify_end().child(
                botijo("moon", moon).cursor_pointer().on_click(cx.listener(|gallery, _, _, cx| {
                    gallery.is_dark = !gallery.is_dark;
                    cx.notify();
                })),
            ))
            .child(self.large.clone())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(34.))
                            .font_weight(FontWeight::BOLD)
                            .child(capital(state.name())),
                    )
                    .child(div().text_color(theme.dim).child(CAPTIONS[state as usize])),
            )
            .child(self.code(&theme, cx))
    }

    fn code(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("code")
            .w_full()
            .p(px(14.))
            .rounded(px(16.))
            .bg(theme.paper)
            .font_family("monospace")
            .text_size(px(12.))
            .line_height(px(18.))
            .text_color(if self.is_copied { theme.ink } else { theme.dim })
            .cursor_pointer()
            .hover(|style| style.text_color(theme.ink))
            .child(if self.is_copied { "Copied.".into() } else { self.look.code() })
            .on_click(cx.listener(|gallery, _, _, cx| gallery.copy(cx)))
    }
}

/// A row of the panel: what it is about, and what there is to choose from.
fn section(name: &'static str, theme: &Theme, body: impl IntoElement) -> impl IntoElement {
    div()
        .id(name)
        .flex()
        .gap(px(12.))
        .child(
            div()
                .w(px(76.))
                .flex_none()
                .pt(px(10.))
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.ink)
                .child(name),
        )
        .child(body)
}

fn grid(cells: Vec<AnyElement>) -> impl IntoElement {
    div().flex_1().grid().grid_cols(COLUMNS).gap(px(4.)).children(cells)
}

fn rgb_from(color: Color) -> Rgba {
    let botijo_gpui::Rgb(red, green, blue) = color.rgb();

    Rgba {
        r: f32::from(red) / 255.0,
        g: f32::from(green) / 255.0,
        b: f32::from(blue) / 255.0,
        a: 1.0,
    }
}

fn capital(name: &str) -> String {
    name[..1].to_uppercase() + &name[1..]
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(self.is_dark);
        let colors = div().flex_1().flex().flex_wrap().gap(px(6.)).children(self.colors(cx));

        div()
            .size_full()
            .flex()
            .gap(px(20.))
            .p(px(20.))
            .bg(theme.paper)
            .text_color(theme.ink)
            .child(self.stage(cx))
            .child(
                div()
                    .id("panel")
                    .flex_1()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(px(12.))
                    .child(section("States", &theme, grid(self.states(cx))))
                    .child(section("Finishes", &theme, grid(self.finishes(cx))))
                    .child(section("Shapes", &theme, grid(self.shapes(cx))))
                    .child(section("Gestures", &theme, grid(self.actors())))
                    .child(section("Colours", &theme, colors)),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(1240.), px(800.)), cx)),
            titlebar: Some(TitlebarOptions { title: Some("botijo".into()), ..Default::default() }),
            ..Default::default()
        };

        cx.open_window(options, |window, cx| cx.new(|cx| Gallery::new(window, cx)))
            .detach_and_log_err(cx);
        cx.activate(true);
    });
}
