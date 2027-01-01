//! Bots in the buffers of ratatui.

use std::time::Duration;

use botijo::{
    Animate, Color as Dye, Gesture, Options, Rgb, Shape, State,
    terminal::{Blocks, Colors},
};
use botijo_ratatui::{Botijo, BotijoState};
use ratatui::{
    buffer::{Buffer, Cell},
    layout::{Position, Rect},
    style::{Color, Modifier, Style},
    widgets::{StatefulWidget, Widget},
};

const FRAME: Duration = Duration::from_millis(33);
const NIGHT: Color = Color::Rgb(20, 20, 40);

fn circle() -> Options {
    Options::new("ada").shape(Shape::Circle).color(Dye::Milk)
}

fn draw(widget: &Botijo, area: Rect, buffer: &mut Buffer, bot: &mut BotijoState) {
    widget.render(area, buffer, bot);
}

/// The cells of an area that are not blank.
fn drawn(buffer: &Buffer, area: Rect) -> Vec<Position> {
    area.positions().filter(|at| buffer[*at] != Cell::EMPTY).collect()
}

/// The middle of what is dark inside of a body of milk, across.
fn eyes_at(buffer: &Buffer) -> f64 {
    let is_dark = |color| matches!(color, Color::Rgb(red, ..) if red < 90);
    let eyes: Vec<f64> = buffer
        .area
        .positions()
        .filter(|at| is_dark(buffer[*at].fg) || is_dark(buffer[*at].bg))
        .map(|at| f64::from(at.x))
        .collect();

    eyes.iter().sum::<f64>() / eyes.len() as f64
}

#[test]
fn should_draw_over_what_was_there() {
    let area = Rect::new(0, 0, 20, 10);
    let mut buffer = Buffer::empty(area);
    let style = Style::new().bg(NIGHT).fg(Color::Yellow).add_modifier(Modifier::UNDERLINED);

    for y in 0..10 {
        buffer.set_string(0, y, "text text text text ", style);
    }

    let before = buffer.clone();

    draw(&Botijo::new(), area, &mut buffer, &mut BotijoState::new(circle()));

    let middle = &buffer[(10, 2)];

    for corner in [(0, 0), (19, 0), (0, 9), (19, 9)] {
        assert_eq!(buffer[corner], before[corner]);
    }

    assert_ne!(middle.symbol(), before[(10, 2)].symbol());
    assert_eq!(middle.modifier, Modifier::empty());

    // The edge of the body has the same background as the text around it.
    let has_edge = area
        .positions()
        .any(|at| buffer[at].bg == NIGHT && ["▀", "▄"].contains(&buffer[at].symbol()));

    assert!(has_edge);
}

#[test]
fn should_melt_into_a_background_that_is_known() {
    let area = Rect::new(0, 0, 24, 12);
    let colors = |widget: &Botijo| {
        let mut buffer = Buffer::empty(area);

        draw(widget, area, &mut buffer, &mut BotijoState::new(circle()));

        area.positions().filter(|at| matches!(buffer[*at].fg, Color::Rgb(60..140, _, _))).count()
    };

    assert_eq!(colors(&Botijo::new()), 0);
    assert!(colors(&Botijo::new().background(Rgb::BLACK)) > 0);
}

#[test]
fn should_stay_within_its_area() {
    let screen = Rect::new(0, 0, 40, 20);

    for area in [
        Rect::new(10, 5, 16, 8),
        Rect::new(0, 0, 40, 1),
        Rect::new(39, 0, 1, 20),
        Rect::new(30, 15, 16, 8),
        Rect::new(3, 3, 0, 0),
        Rect::new(100, 100, 16, 8),
    ] {
        let mut buffer = Buffer::empty(screen);
        let mut bot = BotijoState::new(circle().state(State::Excited));

        for _ in 0..40 {
            bot.advance(FRAME);
            buffer.reset();
            draw(&Botijo::new(), area, &mut buffer, &mut bot);

            assert!(drawn(&buffer, screen).iter().all(|at| area.contains(*at)), "{area}");
        }

        assert_eq!(bot.area(), area.intersection(screen));
    }
}

#[test]
fn should_look_at_the_pointer() {
    let screen = Rect::new(0, 0, 60, 20);
    let area = Rect::new(20, 5, 20, 10);
    let widget = Botijo::new().blocks(Blocks::Octant);
    let eyes_with = |pointer: Position| {
        let mut buffer = Buffer::empty(screen);
        let mut bot = BotijoState::new(circle().follow(true));

        draw(&widget, area, &mut buffer, &mut bot);
        bot.set_pointer(pointer);

        for _ in 0..30 {
            bot.advance(FRAME);
        }

        buffer.reset();
        draw(&widget, area, &mut buffer, &mut bot);
        eyes_at(&buffer)
    };
    let [left, right] = [(0, 10), (59, 10)].map(|at| eyes_with(at.into()));

    assert!(left + 1.0 < 29.5 && 29.5 < right - 1.0, "{left} and {right}");
}

#[test]
fn should_look_at_a_cell_that_it_was_told_before_it_was_drawn() {
    let area = Rect::new(0, 0, 20, 10);
    let mut buffer = Buffer::empty(area);
    let mut bot = BotijoState::new(circle());

    bot.look_at(Position::new(19, 5));
    draw(&Botijo::new(), area, &mut buffer, &mut bot);

    for _ in 0..30 {
        bot.advance(FRAME);
    }

    buffer.reset();
    draw(&Botijo::new(), area, &mut buffer, &mut bot);

    assert!(eyes_at(&buffer) > 10.0, "{}", eyes_at(&buffer));
}

#[test]
fn should_rest_until_something_happens() {
    let area = Rect::new(0, 0, 16, 8);
    let mut buffer = Buffer::empty(area);
    let mut bot = BotijoState::new(circle().animate(Animate::Hover).interactive(true));

    assert!(bot.advance(FRAME), "it has never been drawn");
    draw(&Botijo::new(), area, &mut buffer, &mut bot);

    while bot.is_awake() {
        bot.advance(FRAME);
    }

    draw(&Botijo::new(), area, &mut buffer, &mut bot);
    assert!(!bot.advance(FRAME));

    bot.play(Gesture::Hop);
    assert!(bot.is_awake());

    while bot.is_awake() {
        bot.advance(FRAME);
    }

    bot.set_pointer(Position::new(8, 4));
    assert!(bot.is_awake());
    bot.press();
    bot.release();

    let has_moved = (0..10).any(|_| bot.advance(FRAME));

    assert!(has_moved);
}

#[test]
fn should_change_little_by_little() {
    let area = Rect::new(0, 0, 16, 8);
    let mut bot = BotijoState::new(circle());
    let mut before = Buffer::empty(area);

    draw(&Botijo::new(), area, &mut before, &mut bot);
    bot.update(circle().state(State::Success));
    assert_eq!(bot.options().state.name, State::Success.name());

    let mut most = 0;

    for _ in 0..30 {
        let mut after = Buffer::empty(area);

        bot.advance(FRAME);
        draw(&Botijo::new(), area, &mut after, &mut bot);
        most = most.max(before.diff(&after).len());
        before = after;
    }

    assert!((1..128).contains(&most), "{most} of 128 cells in a frame");
}

#[test]
fn should_go_without_colours() {
    let area = Rect::new(0, 0, 16, 8);
    let mut buffer = Buffer::empty(area);
    let widget = Botijo::new().colors(Colors::None);

    draw(&widget, area, &mut buffer, &mut BotijoState::new(circle()));

    assert!(area.positions().any(|at| buffer[at].symbol() == "█"));
    assert!(area.positions().all(|at| buffer[at].fg == Color::Reset));
}

#[test]
fn should_be_a_widget_like_any_other() {
    /// What an app would write.
    struct Card<'a>(&'a mut BotijoState);

    impl Widget for Card<'_> {
        fn render(self, area: Rect, buffer: &mut Buffer) {
            Botijo::new().render(area, buffer, self.0);
        }
    }

    let area = Rect::new(0, 0, 8, 4);
    let mut buffer = Buffer::empty(area);

    Card(&mut BotijoState::new("ada")).render(area, &mut buffer);
    assert_ne!(drawn(&buffer, area), [] as [Position; 0]);
}
