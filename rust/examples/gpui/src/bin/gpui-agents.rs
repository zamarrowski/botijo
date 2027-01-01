//! A crew of agents at work, with a bot for each one. Nobody is behind it: it
//! tells the same story again and again.

use std::time::Duration;

use botijo_gpui::{Animate, Badge, BotijoView, Color, Gesture, Options, Shape, State, botijo};
use gpui::{
    App, Context, Div, Entity, FontWeight, Render, Rgba, ScrollHandle, SharedString,
    TitlebarOptions, Window, WindowAppearance, WindowBounds, WindowOptions, div, font, prelude::*,
    px, rgb, size,
};
use gpui_platform::application;

/// Who is in the crew, and what for. Their looks come from their names.
const CREW: [(&str, &str); 7] = [
    ("gala", "Leads the crew"),
    ("iris", "Finds things out"),
    ("hugo", "Writes the code"),
    ("mina", "Runs the tests"),
    ("lola", "Reviews it all"),
    ("leo", "Ships it"),
    ("echo", "Watches over it"),
];

const GALA: usize = 0;
const IRIS: usize = 1;
const HUGO: usize = 2;
const MINA: usize = 3;
const LOLA: usize = 4;
const LEO: usize = 5;
const ECHO: usize = 6;

/// What happens, step by step: who, what they turn to, what they are at, and
/// what they say if they have something to say.
const STORY: [(usize, State, &str, &str); 29] = [
    (GALA, State::Happy, "Saying hello", "Morning! Today we ship offline mode."),
    (IRIS, State::Reading, "Reading 14 issues", ""),
    (HUGO, State::Thinking, "Thinking about the queue", ""),
    (ECHO, State::Listening, "Listening to the logs", ""),
    (IRIS, State::Searching, "Looking for twins", ""),
    (HUGO, State::Writing, "Editing queue.rs", ""),
    (GALA, State::Idle, "All ears", ""),
    (IRIS, State::Success, "Found it", "All 14 issues are the same bug: trains eat drafts."),
    (LOLA, State::Reading, "Reading the plan", ""),
    (HUGO, State::Working, "Building", ""),
    (HUGO, State::Success, "It builds", "Drafts stay on the disk until there is a network."),
    (MINA, State::Working, "Running 412 tests", ""),
    (IRIS, State::Sleeping, "Nothing to look into", ""),
    (MINA, State::Error, "2 tests fail", "Close the lid too soon and a draft goes out twice."),
    (HUGO, State::Surprised, "Did not see it coming", ""),
    (LOLA, State::Confused, "Not sure about line 80", ""),
    (HUGO, State::Writing, "Fixing the lid", ""),
    (ECHO, State::Warning, "Frankfurt is slow", "Frankfurt is slow today. I have an eye on it."),
    (HUGO, State::Success, "Fixed", "Each draft has a number now, so it goes out once."),
    (MINA, State::Working, "Running them again", ""),
    (ECHO, State::Listening, "Listening to the logs", ""),
    (MINA, State::Success, "412 of 412", "All 412 pass."),
    (LOLA, State::Love, "Approved", "Approved. Line 80 is my favourite."),
    (LEO, State::Waiting, "Needs your OK", "Everything is ready. Shall I ship it?"),
    (GALA, State::Listening, "Waiting for you", ""),
    (HUGO, State::Idle, "Fingers crossed", ""),
    (LEO, State::Working, "Shipping", ""),
    (LEO, State::Success, "It is live", "Offline mode is live."),
    (GALA, State::Excited, "Celebrating", "And nobody lost a draft. Well done!"),
];

const STEP: Duration = Duration::from_millis(1400);
const LETTER: Duration = Duration::from_millis(28);
/// How many messages it remembers.
const MEMORY: usize = 40;

/// The colours of the window.
struct Theme {
    paper: Rgba,
    ink: Rgba,
    dim: Rgba,
    faint: Rgba,
    line: Rgba,
}

impl Theme {
    fn of(is_dark: bool) -> Self {
        let [paper, ink, dim, faint, line] = if is_dark {
            [0x10_1013, 0xfa_f9f4, 0x9a_9aa3, 0x1a_1a1e, 0x2a_2a30]
        } else {
            [0xff_fefb, 0x17_1719, 0x6c_6c70, 0xf5_f4ef, 0xe8_e7e1]
        }
        .map(rgb);

        Self { paper, ink, dim, faint, line }
    }
}

struct Agent {
    state: State,
    doing: SharedString,
    bot: Entity<BotijoView>,
}

/// Something that somebody said: one of the crew, or you.
struct Message {
    id: usize,
    who: Option<usize>,
    state: State,
    text: &'static str,
    /// How much of it is there already.
    said: usize,
}

impl Message {
    /// Whether it is still being said.
    fn goes_on(&self) -> bool {
        self.said < self.text.len()
    }
}

struct Crew {
    agents: Vec<Agent>,
    messages: Vec<Message>,
    /// What comes next in the story.
    next: usize,
    /// Who is on stage, and the large bot that turns into each of them.
    lead: usize,
    face: Entity<BotijoView>,
    is_dark: bool,
    font: SharedString,
    scroll: ScrollHandle,
}

impl Crew {
    fn new(window: &Window, cx: &mut Context<Self>) -> Self {
        let agents = CREW.map(|(name, _)| Agent {
            state: State::Idle,
            doing: "Just arrived".into(),
            bot: cx.new(|cx| BotijoView::new(Options::new(name).size(40.0), cx)),
        });
        let appearance = window.appearance();

        cx.spawn(async move |crew, cx| {
            while let Ok(pause) = crew.update(cx, Crew::go_on) {
                cx.background_executor().timer(pause).await;
            }
        })
        .detach();

        Self {
            agents: agents.into(),
            messages: Vec::new(),
            next: 0,
            lead: GALA,
            face: cx.new(|cx| BotijoView::new(on_stage(GALA, State::Idle), cx)),
            is_dark: matches!(appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark),
            font: font_of(cx),
            scroll: ScrollHandle::new(),
        }
    }

    /// Goes on with the story, and says how long to wait for what comes after.
    fn go_on(&mut self, cx: &mut Context<Self>) -> Duration {
        cx.notify();

        if self.messages.last().is_some_and(Message::goes_on) {
            return self.talk(cx);
        }

        let (who, state, doing, says) = STORY[self.next % STORY.len()];
        let agent = &mut self.agents[who];

        self.next += 1;
        agent.state = state;
        agent.doing = doing.into();
        agent.bot.update(cx, |bot, cx| bot.set_options(look_of(who, state).size(40.0), cx));

        if who == self.lead || !says.is_empty() {
            self.show(who, cx);
        }

        if says.is_empty() {
            return STEP;
        }

        self.say(Some(who), state, says);
        LETTER
    }

    /// Says one more letter of the last message, as loud as it sounds.
    fn talk(&mut self, cx: &mut Context<Self>) -> Duration {
        let Some(message) = self.messages.last_mut() else { return STEP };
        let letter = message.text[message.said..].chars().next().unwrap_or(' ');
        let level = match letter {
            'a' | 'e' | 'i' | 'o' | 'u' => 0.9,
            letter if letter.is_alphanumeric() => 0.5,
            _ => 0.0,
        };

        message.said += letter.len_utf8();
        self.scroll.scroll_to_bottom();

        let is_over = message.said == message.text.len();
        let (state, level) =
            if is_over { (message.state, None) } else { (State::Speaking, Some(level)) };

        // You may have called somebody else on stage.
        if message.who == Some(self.lead) {
            self.face.update(cx, |face, cx| {
                face.set_options(face.options().clone().state(state).level(level), cx);
            });
        }

        if is_over { STEP } else { LETTER }
    }

    fn say(&mut self, who: Option<usize>, state: State, text: &'static str) {
        let id = self.messages.last().map_or(0, |message| message.id + 1);
        let said = if who.is_some() { 0 } else { text.len() };

        // Whoever was talking gives way.
        if let Some(last) = self.messages.last_mut() {
            last.said = last.text.len();
        }

        self.messages.push(Message { id, who, state, text, said });
        self.messages.drain(..self.messages.len().saturating_sub(MEMORY));
        self.scroll.scroll_to_bottom();
    }

    /// Calls somebody on stage. Whoever is talking goes on with it there.
    fn show(&mut self, who: usize, cx: &mut Context<Self>) {
        let mut look = on_stage(who, self.agents[who].state);

        if self.messages.last().is_some_and(|last| last.who == Some(who) && last.goes_on()) {
            look = look.state(State::Speaking);
        }

        self.lead = who;
        self.face.update(cx, |face, cx| face.set_options(look, cx));
        cx.notify();
    }

    /// Everyone reacts to what you say.
    fn answer(&mut self, text: &'static str, gesture: Gesture, cx: &mut Context<Self>) {
        self.say(None, State::Idle, text);
        self.show(self.lead, cx);

        for bot in self.agents.iter().map(|agent| &agent.bot).chain([&self.face]) {
            bot.update(cx, |bot, cx| bot.play(gesture, cx));
        }
    }

    fn sidebar(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let agents = self.agents.iter().enumerate().map(|(who, agent)| {
            div()
                .id(who)
                .flex()
                .items_center()
                .gap(px(12.))
                .p(px(8.))
                .rounded(px(16.))
                .cursor_pointer()
                .when(who == self.lead, |row| row.bg(theme.line))
                .hover(|style| style.bg(theme.line))
                .child(agent.bot.clone())
                .child(
                    div()
                        .min_w_0()
                        .child(name_of(who))
                        .child(note(theme).truncate().child(agent.doing.clone())),
                )
                .on_click(cx.listener(move |crew, _, _, cx| {
                    crew.show(who, cx);
                    crew.agents[who].bot.update(cx, |bot, cx| bot.play(Gesture::Hop, cx));
                }))
        });

        div()
            .w(px(272.))
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(4.))
            .p(px(12.))
            .bg(theme.faint)
            .child(title().text_size(px(20.)).px(px(8.)).py(px(10.)).child("Offline mode"))
            .children(agents)
    }

    fn stage(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let doing = self.agents[self.lead].doing.clone();
        let (color, state) = if self.is_dark {
            (Color::Lilac, State::Sleeping)
        } else {
            (Color::Honey, State::Happy)
        };
        let moon = Options::new("moon").shape(Shape::Circle).color(color).state(state).size(36.0);

        div()
            .flex()
            .items_center()
            .gap(px(20.))
            .px(px(28.))
            .py(px(16.))
            .border_b_1()
            .border_color(theme.line)
            .child(self.face.clone())
            .child(
                div()
                    .flex_1()
                    .child(name_of(self.lead).text_size(px(26.)).line_height(px(34.)))
                    .child(note(theme).text_size(px(15.)).child(CREW[self.lead].1))
                    .child(note(theme).text_size(px(15.)).text_color(theme.ink).child(doing)),
            )
            .child(botijo("moon", moon.interactive(true)).cursor_pointer().on_click(cx.listener(
                |crew, _, _, cx| {
                    crew.is_dark = !crew.is_dark;
                    cx.notify();
                },
            )))
    }

    fn feed(&self, theme: &Theme) -> impl IntoElement {
        div()
            .id("feed")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex()
            .flex_col()
            .gap(px(18.))
            .px(px(28.))
            .py(px(20.))
            .children(self.messages.iter().map(|message| match message.who {
                Some(who) => theirs(who, message, theme),
                None => yours(message, theme),
            }))
    }
}

/// Those who need you wave a badge.
fn look_of(who: usize, state: State) -> Options {
    let badge = match state {
        State::Waiting => Badge::Question,
        State::Warning => Badge::Warning,
        State::Error => Badge::Error,
        _ => Badge::Hidden,
    };

    Options::new(CREW[who].0).state(state).badge(badge)
}

fn on_stage(who: usize, state: State) -> Options {
    look_of(who, state).size(96.0).follow(true).interactive(true)
}

/// The bot next to a message talks while it is being said. Then it keeps the
/// face that it had, and only moves under the pointer.
fn theirs(who: usize, message: &Message, theme: &Theme) -> Div {
    let bot = Options::new(CREW[who].0).size(36.0);
    let bot = if message.goes_on() {
        bot.state(State::Speaking)
    } else {
        bot.state(message.state).animate(Animate::Hover)
    };
    let minutes = 41 + message.id * 2;
    let time = format!("{}:{:02}", 9 + minutes / 60 % 12, minutes % 60);

    div().flex().gap(px(12.)).child(botijo(("message", message.id), bot)).child(
        div()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(8.))
                    .child(name_of(who))
                    .child(note(theme).text_size(px(12.)).child(time)),
            )
            .child(message.text[..message.said].to_owned()),
    )
}

fn yours(message: &Message, theme: &Theme) -> Div {
    div().flex().justify_end().child(
        div()
            .px(px(16.))
            .py(px(9.))
            .rounded(px(20.))
            .bg(theme.ink)
            .text_color(theme.paper)
            .child(message.text),
    )
}

fn replies(theme: &Theme, cx: &mut Context<Crew>) -> impl IntoElement {
    let replies = [
        ("Ship it", Gesture::Nod),
        ("Nice work!", Gesture::Flip),
        ("Hold on", Gesture::Gasp),
        ("Take a break", Gesture::Sigh),
    ];

    div().flex().gap(px(8.)).px(px(28.)).pb(px(20.)).pt(px(4.)).children(replies.map(
        |(text, gesture)| {
            div()
                .id(text)
                .px(px(16.))
                .py(px(9.))
                .rounded_full()
                .bg(theme.faint)
                .border_1()
                .border_color(theme.line)
                .cursor_pointer()
                .hover(|style| style.bg(theme.line))
                .child(text)
                .on_click(cx.listener(move |crew, _, _, cx| crew.answer(text, gesture, cx)))
        },
    ))
}

fn title() -> Div {
    div().font_weight(FontWeight::BOLD)
}

fn name_of(who: usize) -> Div {
    let name = CREW[who].0;

    title().child(name[..1].to_uppercase() + &name[1..])
}

fn note(theme: &Theme) -> Div {
    div().text_size(px(13.)).text_color(theme.dim)
}

/// The first font with bold letters. On Linux, the one of the system has none.
fn font_of(cx: &App) -> SharedString {
    let known = [".SystemUIFont", "Inter", "Adwaita Sans", "Cantarell", "Noto Sans", "DejaVu Sans"];
    let has_bold = |name: &&'static str| {
        let [regular, bold] = [font(*name), font(*name).bold()];

        cx.text_system().resolve_font(&regular) != cx.text_system().resolve_font(&bold)
    };

    known.into_iter().find(has_bold).unwrap_or(known[0]).into()
}

impl Render for Crew {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(self.is_dark);

        div()
            .size_full()
            .flex()
            .bg(theme.paper)
            .text_color(theme.ink)
            .text_size(px(15.))
            .line_height(px(22.))
            .font_family(self.font.clone())
            .child(self.sidebar(&theme, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(self.stage(&theme, cx))
                    .child(self.feed(&theme))
                    .child(replies(&theme, cx)),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(1080.), px(720.)), cx)),
            titlebar: Some(TitlebarOptions { title: Some("Crew".into()), ..Default::default() }),
            ..Default::default()
        };

        cx.open_window(options, |window, cx| cx.new(|cx| Crew::new(window, cx)))
            .detach_and_log_err(cx);
        cx.activate(true);
    });
}
