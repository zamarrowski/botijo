//! Every state, finish, shape, colour and gesture, to click on.
//!
//! ```sh
//! cargo run --release -p botijo-iced --example iced-gallery
//! ```

use botijo_iced::{
    Animate, Botijo, Finish, Gesture, Rgb, Shape, State,
    botijo::{self, traits_of},
    play,
};
use iced::{
    Background, Center, Color, Element, Fill, Font, Padding, Task, Theme, border, clipboard,
    theme::Palette,
    widget::{
        Button, button, center_x, column, container, row, scrollable, space, text, text_input,
    },
};

const CREW: [&str; 6] = ["ada", "bob", "cleo", "dan", "eva", "fay"];
/// Nine of these fit in a row, as many as finishes.
const TILE: u32 = 68;
/// The large bot, which plays the gestures.
const STAR: &str = "star";

/// What has been chosen so far. A bot gets the rest from its name.
struct Gallery {
    name: String,
    state: State,
    finish: Finish,
    shape: Option<Shape>,
    color: Option<botijo::Color>,
    is_dark: bool,
}

#[derive(Clone, Copy, Debug)]
enum Choice {
    State(State),
    Finish(Finish),
    Shape(Shape),
    Color(botijo::Color),
}

#[derive(Clone, Debug)]
enum Message {
    Rename(String),
    Meet(&'static str),
    Choose(Choice),
    Play(Gesture),
    Copy,
    ChangeLight,
}

fn main() -> iced::Result {
    iced::application(Gallery::default, Gallery::update, Gallery::view)
        .title("botijo")
        .theme(Gallery::theme)
        .window_size((1080.0, 760.0))
        .run()
}

/// Some of a colour on top of another.
fn mix(under: Color, over: Color, share: f32) -> Color {
    let blend = |under: f32, over: f32| under + (over - under) * share;

    Color::from_rgb(blend(under.r, over.r), blend(under.g, over.g), blend(under.b, over.b))
}

/// Chooses something, or lets go of it if it was chosen already.
fn toggle<T: PartialEq>(chosen: &mut Option<T>, value: T) {
    *chosen = if chosen.as_ref() == Some(&value) { None } else { Some(value) };
}

fn pill(label: &str) -> Button<'_, Message> {
    button(text(label).size(15).width(Fill).align_x(Center)).width(64).padding([8, 0]).style(
        |theme: &Theme, status| {
            let Palette { background, text, .. } = theme.palette();
            let share = if status == button::Status::Hovered { 0.15 } else { 0.0 };

            button::Style {
                background: Some(mix(background, text, share).scale_alpha(0.7).into()),
                text_color: text,
                border: border::rounded(17),
                ..button::Style::default()
            }
        },
    )
}

/// A bot to choose, with what it is called.
fn tile(bot: Botijo<Message>, name: &str, choice: Choice, is_chosen: bool) -> Element<'_, Message> {
    let bot = bot.size(48).animate(Animate::Hover);
    let name = text(name).size(12).style(move |theme: &Theme| {
        let Palette { background, text, .. } = theme.palette();
        let share = if is_chosen { 1.0 } else { 0.65 };

        text::Style { color: Some(mix(background, text, share)) }
    });
    let content = column![bot, name].spacing(6).width(Fill).align_x(Center);

    button(content)
        .width(TILE)
        .padding(Padding::ZERO.top(8).bottom(7))
        .on_press(Message::Choose(choice))
        .style(move |theme: &Theme, status| {
            let Palette { background, text, .. } = theme.palette();
            let share = match status {
                _ if is_chosen => 0.12,
                button::Status::Hovered | button::Status::Pressed => 0.05,
                _ => 0.0,
            };

            button::Style {
                background: Some(mix(background, text, share).into()),
                text_color: text,
                border: border::rounded(18),
                ..button::Style::default()
            }
        })
        .into()
}

/// A scrollbar that nobody notices until they need it.
fn slim(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let Palette { background, text, .. } = theme.palette();
    let mut style = scrollable::default(theme, status);

    style.vertical_rail.background = None;
    style.vertical_rail.scroller.background = mix(background, text, 0.15).into();
    style
}

fn section<'a>(
    title: &'a str,
    tiles: impl Iterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    column![text(title).size(22), row(tiles).spacing(2).wrap().vertical_spacing(2)]
        .spacing(10)
        .into()
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            name: CREW[0].to_owned(),
            state: State::Idle,
            finish: Finish::Gloss,
            shape: None,
            color: None,
            is_dark: false,
        }
    }
}

impl Gallery {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Rename(name) => self.name = name,
            Message::Meet(name) => {
                *self = Self { name: name.to_owned(), is_dark: self.is_dark, ..Self::default() };
            }
            Message::ChangeLight => self.is_dark = !self.is_dark,
            Message::Play(gesture) => return play(STAR, gesture),
            Message::Copy => {
                return Task::batch([clipboard::write(self.code()), play(STAR, Gesture::Nod)]);
            }
            Message::Choose(choice) => match choice {
                Choice::State(state) => self.state = state,
                Choice::Finish(finish) => self.finish = finish,
                Choice::Shape(shape) => toggle(&mut self.shape, shape),
                Choice::Color(color) => toggle(&mut self.color, color),
            },
        }

        Task::none()
    }

    /// The colours of the page and of its text, by day and by night.
    fn theme(&self) -> Theme {
        let (base, paper, ink) = if self.is_dark {
            (Palette::DARK, [16, 16, 19], [250, 249, 244])
        } else {
            (Palette::LIGHT, [252, 251, 247], [23, 23, 25])
        };
        let [background, text] = [paper, ink].map(|[r, g, b]| Color::from_rgb8(r, g, b));

        Theme::custom("botijo", Palette { background, text, ..base })
    }

    fn bot(&self) -> Botijo<Message> {
        let mut bot = botijo_iced::botijo(self.name.as_str()).state(self.state).finish(self.finish);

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
        let Self { name, state, finish, shape, color, .. } = self;
        let calls = [
            Some(format!("botijo({name:?})")),
            (*state != State::Idle).then(|| format!(".state(State::{state:?})")),
            (*finish != Finish::Gloss).then(|| format!(".finish(Finish::{finish:?})")),
            shape.map(|shape| format!(".shape(Shape::{shape:?})")),
            color.map(|color| format!(".color(Color::{color:?})")),
        ];

        calls.into_iter().flatten().collect::<Vec<_>>().join("\n    ")
    }

    fn view(&self) -> Element<'_, Message> {
        let choices = column![self.states(), self.finishes(), self.shapes(), self.colors()]
            .spacing(24)
            .padding(24);
        let bar = scrollable::Scrollbar::new().width(4).scroller_width(4).margin(4);
        let choices = scrollable(choices)
            .direction(scrollable::Direction::Vertical(bar))
            .style(slim)
            .width(Fill);

        row![self.stage(), choices].into()
    }

    /// The bot in large, its name and what it can do.
    fn stage(&self) -> Element<'_, Message> {
        let Rgb(red, green, blue) = self.color.unwrap_or(traits_of(&self.name).color).rgb();
        let color = Color::from_rgb8(red, green, blue);
        let light = if self.is_dark { "Light" } else { "Dark" };
        let bot = self
            .bot()
            .id(STAR)
            .size(300)
            .follow(true)
            .interactive(true)
            .shadow(true)
            .on_press(Message::Play(Gesture::Spin));
        let gestures = Gesture::ALL
            .iter()
            .map(|gesture| pill(gesture.name()).on_press(Message::Play(*gesture)).into());
        let crew = CREW.map(|name| {
            botijo_iced::botijo(name)
                .size(44)
                .follow(true)
                .interactive(true)
                .on_press(Message::Meet(name))
                .into()
        });

        container(column![
            row![
                text("botijo").size(20),
                space::horizontal(),
                pill(light).on_press(Message::ChangeLight)
            ]
            .align_y(Center),
            space().height(20),
            center_x(bot),
            self.name_field(),
            row(gestures).spacing(6).wrap().vertical_spacing(6),
            space().height(8),
            button(text(self.code()).font(Font::MONOSPACE).size(13))
                .padding([6, 0])
                .style(button::text)
                .on_press(Message::Copy),
            space::vertical(),
            row(crew).spacing(16),
        ])
        .padding(28)
        .width(400)
        .height(Fill)
        .style(move |theme: &Theme| mix(theme.palette().background, color, 0.3).into())
        .into()
    }

    fn name_field(&self) -> Element<'_, Message> {
        text_input("Any name", &self.name)
            .on_input(Message::Rename)
            .size(48)
            .align_x(Center)
            .style(|theme: &Theme, status| text_input::Style {
                background: Background::Color(Color::TRANSPARENT),
                border: border::width(0),
                ..text_input::default(theme, status)
            })
            .into()
    }

    fn states(&self) -> Element<'_, Message> {
        section(
            "States",
            State::ALL.iter().map(|state| {
                let bot = self.bot().state(*state);

                tile(bot, state.name(), Choice::State(*state), *state == self.state)
            }),
        )
    }

    fn finishes(&self) -> Element<'_, Message> {
        section(
            "Finishes",
            Finish::ALL.iter().map(|finish| {
                let bot = self.bot().state(State::Idle).finish(*finish);

                tile(bot, finish.name(), Choice::Finish(*finish), *finish == self.finish)
            }),
        )
    }

    fn shapes(&self) -> Element<'_, Message> {
        section(
            "Shapes",
            Shape::ALL.iter().map(|shape| {
                let bot = self.bot().state(State::Idle).shape(*shape);

                tile(bot, shape.name(), Choice::Shape(*shape), Some(*shape) == self.shape)
            }),
        )
    }

    fn colors(&self) -> Element<'_, Message> {
        section(
            "Colours",
            botijo::Color::ALL.iter().map(|color| {
                let bot = self.bot().state(State::Idle).color(*color);

                tile(bot, color.name(), Choice::Color(*color), Some(*color) == self.color)
            }),
        )
    }
}
