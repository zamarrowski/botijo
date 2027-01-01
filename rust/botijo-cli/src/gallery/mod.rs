mod panel;
mod picks;
mod stage;

use std::{
    io::{self, IsTerminal},
    iter, mem,
    time::Duration,
};

use botijo::{Drawing, Rgb, State, terminal::Profile};
use botijo_ratatui::{Botijo, BotijoState};
use ratatui::{
    Frame,
    buffer::Buffer,
    crossterm::event::{Event, KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind},
    layout::{Alignment, Constraint, Layout, Position, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{StatefulWidget, Widget},
};

use crate::{
    args::Gallery,
    print,
    session::{Clock, Session, events},
    show::is_interrupt,
};
use panel::{Panel, ink_of};
use picks::{Dice, LISTS, NAMES, Picks, turned};
use stage::Stage;

/// How many columns the lists take.
const PANEL: u16 = 50;
/// The list of gestures is the last one.
const GESTURES: usize = LISTS.len() - 1;
const FAINT: Style = Style::new().add_modifier(Modifier::DIM);

/// What is on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Bot,
    States,
    Crowd,
}

impl View {
    const ALL: [Self; 3] = [Self::Bot, Self::States, Self::Crowd];

    fn title(self) -> &'static str {
        match self {
            Self::Bot => " 1 bot ",
            Self::States => " 2 states ",
            Self::Crowd => " 3 crowd ",
        }
    }

    fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }
}

struct App {
    widget: Botijo,
    profile: Profile,
    picks: Picks,
    dice: Dice,
    view: View,
    hero: BotijoState,
    /// Every state, or a crowd.
    stage: Stage,
    /// The names of the crowd, and which one is chosen.
    crowd: Vec<String>,
    member: usize,
    panel: Panel,
    tabs: [Rect; 3],
    /// Whether the keys write the name.
    is_typing: bool,
    /// The bots have to change, since something else was picked.
    is_stale: bool,
}

pub(crate) fn gallery(gallery: Gallery) -> io::Result<u8> {
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        return Err(io::Error::other("the gallery needs a terminal to show itself in"));
    }

    let profile = gallery.screen.profile(true);
    let clock = gallery.screen.clock();
    let mut app = App::new(gallery, profile);
    let code = live(&mut app, clock)?;

    // What was on the screen is gone, but not how to get it again.
    if code == 0 {
        print(&format!("{}\n", app.picks.command()))?;
    }

    Ok(code)
}

fn live(app: &mut App, mut clock: Clock) -> io::Result<u8> {
    let mut session = Session::full()?;
    let mut has_news = true;

    loop {
        if has_news {
            session.draw(|frame| app.draw(frame))?;
        }

        let events = events(clock.next())?;

        has_news = !events.is_empty();

        if !events.iter().all(|event| app.handle(event)) {
            return Ok(0);
        }

        if let Some(code) = session.exit_code() {
            return Ok(code);
        }

        has_news |= app.advance(clock.tick());
    }
}

/// The colour of a bot and one that can be read on it, as the terminal takes
/// them.
fn accent_of(picks: &Picks, profile: &Profile) -> Style {
    let base = Drawing::still(&picks.chosen()).shapes().colors.base;
    let Rgb(red, green, blue) = base;
    let is_light = u32::from(red) * 2 + u32::from(green) * 5 + u32::from(blue) > 1000;
    let ink = if is_light { Color::Black } else { Color::White };

    match ink_of(base, profile) {
        Some(color) => Style::new().bg(color).fg(ink),
        None => Style::new().add_modifier(Modifier::REVERSED),
    }
}

impl App {
    fn new(gallery: Gallery, profile: Profile) -> Self {
        let picks = Picks::new(gallery.bot);
        let hero = BotijoState::new(picks.chosen());

        Self {
            widget: gallery.screen.widget(&profile),
            profile,
            picks,
            dice: Dice::new(),
            view: View::Bot,
            hero,
            stage: Stage::default(),
            crowd: NAMES.map(str::to_owned).to_vec(),
            member: 0,
            panel: Panel::default(),
            tabs: [Rect::ZERO; 3],
            is_typing: false,
            is_stale: true,
        }
    }

    fn draw(&mut self, frame: &mut Frame) {
        let [top, body, command, keys] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        let accent = accent_of(&self.picks, &self.profile);
        let buffer = frame.buffer_mut();

        self.draw_tabs(top, buffer, accent);

        match self.view {
            View::Bot => {
                let side = PANEL.min(body.width * 2 / 3);
                let [hero, _, panel] = Layout::horizontal([
                    Constraint::Fill(1),
                    Constraint::Length(1),
                    Constraint::Length(side),
                ])
                .areas(body);

                (&self.widget).render(hero, buffer, &mut self.hero);
                self.panel.draw(panel, buffer, &self.picks, &self.profile, accent);
            }
            View::States | View::Crowd => {
                self.recast(body);

                let chosen =
                    if self.view == View::States { self.picks.place(0) } else { self.member };

                self.stage.draw(body, buffer, &self.widget, chosen, accent);
            }
        }

        Line::from(vec![Span::styled("$ ", FAINT), Span::raw(self.picks.command())])
            .alignment(Alignment::Center)
            .render(command, buffer);
        Line::styled(self.keys(), FAINT).alignment(Alignment::Center).render(keys, buffer);
    }

    fn keys(&self) -> &'static str {
        match self.view {
            _ if self.is_typing => "write a name   enter done",
            View::Bot => {
                "↑↓ list   ←→ pick   space gesture   n name   r random   tab view   q quit"
            }
            _ => "↑↓←→ choose   enter see it   space gesture   r random   tab view   q quit",
        }
    }

    fn draw_tabs(&mut self, area: Rect, buffer: &mut Buffer, accent: Style) {
        let mut left = area.x;

        for (view, tab) in View::ALL.into_iter().zip(&mut self.tabs) {
            let width = view.title().len() as u16;
            let style = if view == self.view { accent } else { FAINT };

            *tab = Rect::new(left, area.y, width, 1).intersection(area);
            Line::styled(view.title(), style).render(*tab, buffer);
            left += width + 1;
        }

        let cursor = if self.is_typing { "▏" } else { "" };
        let name = Line::from(vec![
            Span::styled("name ", FAINT),
            Span::styled(&*self.picks.name, Style::new().add_modifier(Modifier::BOLD)),
            Span::raw(cursor),
            Span::raw(" "),
        ]);
        let right = Rect { x: left, width: area.right().saturating_sub(left), ..area };

        name.alignment(Alignment::Right).render(right.intersection(area), buffer);
    }

    /// Brings to the stage whoever has to be there.
    fn recast(&mut self, area: Rect) {
        let bots = if self.view == View::States {
            let bot =
                |state: &State| (state.name().to_owned(), self.picks.bot(&self.picks.name, *state));

            State::ALL.iter().map(bot).collect()
        } else {
            let bot = |name: &String| (name.clone(), self.picks.bot(name, self.picks.state()));

            self.crowd.iter().take(Stage::room_in(area)).map(bot).collect()
        };

        self.stage.cast(bots);
    }

    fn advance(&mut self, elapsed: Duration) -> bool {
        if mem::take(&mut self.is_stale) {
            self.hero.update(self.picks.chosen());
        }

        match self.view {
            View::Bot => self.hero.advance(elapsed),
            _ => self.stage.advance(elapsed),
        }
    }

    /// Everybody on the screen.
    fn bots(&mut self) -> Box<dyn Iterator<Item = &mut BotijoState> + '_> {
        match self.view {
            View::Bot => Box::new(iter::once(&mut self.hero)),
            _ => Box::new(self.stage.bots()),
        }
    }

    /// Reacts to what somebody does. Returns whether to go on.
    fn handle(&mut self, event: &Event) -> bool {
        match event {
            Event::Key(key) if is_interrupt(*key) => return false,
            Event::Key(key) if self.is_typing => self.write(*key),
            Event::Key(key) => return self.press(*key),
            Event::Mouse(mouse) => self.point(*mouse),
            _ => {}
        }

        true
    }

    /// Writes the name of the bot, which turns into another one with each letter.
    fn write(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(letter) => self.picks.name.push(letter),
            KeyCode::Backspace => {
                self.picks.name.pop();
            }
            KeyCode::Enter | KeyCode::Esc | KeyCode::Tab => self.is_typing = false,
            _ => {}
        }

        self.is_stale = true;
    }

    fn press(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return false,
            KeyCode::Char('1') => self.view = View::Bot,
            KeyCode::Char('2') => self.view = View::States,
            KeyCode::Char('3') => self.view = View::Crowd,
            KeyCode::Tab => self.view = self.view.next(),
            KeyCode::Char(' ') => self.gesture(),
            KeyCode::Char('n') => {
                self.view = View::Bot;
                self.is_typing = true;
            }
            KeyCode::Char('r') => {
                self.picks.shuffle(&mut self.dice);
                self.crowd.rotate_left(7);
            }
            KeyCode::Enter => self.see(),
            KeyCode::Up | KeyCode::Char('k') => self.go(0, -1),
            KeyCode::Down | KeyCode::Char('j') => self.go(0, 1),
            KeyCode::Left | KeyCode::Char('h') => self.go(-1, 0),
            KeyCode::Right | KeyCode::Char('l') => self.go(1, 0),
            _ => {}
        }

        self.is_stale = true;
        true
    }

    /// Follows the arrows of the keyboard.
    fn go(&mut self, across: isize, down: isize) {
        let steps = across + down * self.stage.columns();

        match self.view {
            View::Bot if down != 0 => self.panel.go(down),
            View::Bot => {
                let list = self.panel.list();

                self.picks.turn(list, across);

                if list == GESTURES {
                    self.gesture();
                }
            }
            View::States => self.picks.turn(0, steps),
            View::Crowd => {
                let count = self.stage.bots().count();

                self.member = turned(self.member, steps, count);
            }
        }
    }

    /// Takes the chosen bot to the first view.
    fn see(&mut self) {
        if self.view == View::Crowd
            && let Some(name) = self.crowd.get(self.member)
        {
            self.picks.name.clone_from(name);
        }

        self.view = View::Bot;
        self.is_stale = true;
    }

    fn gesture(&mut self) {
        if let Some(gesture) = self.picks.gesture() {
            self.bots().for_each(|bot| bot.play(gesture));
        }
    }

    fn point(&mut self, mouse: MouseEvent) {
        let place = Position::new(mouse.column, mouse.row);

        for bot in self.bots() {
            bot.set_pointer(place);

            match mouse.kind {
                MouseEventKind::Down(_) => bot.press(),
                MouseEventKind::Up(_) => bot.release(),
                _ => {}
            }
        }

        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => self.click(place),
            MouseEventKind::ScrollUp => self.scroll(place, -1),
            MouseEventKind::ScrollDown => self.scroll(place, 1),
            _ => {}
        }
    }

    fn click(&mut self, place: Position) {
        if let Some(tab) = self.tabs.iter().position(|tab| tab.contains(place)) {
            self.view = View::ALL[tab];
        } else if self.view == View::Bot {
            self.choose(place);
        } else if let Some(at) = self.stage.at(place) {
            match self.view {
                View::States => self.picks.pick(0, at),
                _ => self.member = at,
            }
        }

        self.is_stale = true;
    }

    /// Picks what is written at a place of the lists.
    fn choose(&mut self, place: Position) {
        if let Some((list, at)) = self.panel.at(place) {
            self.panel.focus(list);
            self.picks.pick(list, at);

            if list == GESTURES {
                self.gesture();
            }
        }
    }

    /// Goes through the list that is under the pointer.
    fn scroll(&mut self, place: Position, steps: isize) {
        if self.view == View::Bot
            && let Some(list) = self.panel.list_at(place)
        {
            self.panel.focus(list);
            self.picks.turn(list, steps);
            self.is_stale = true;
        }
    }
}
