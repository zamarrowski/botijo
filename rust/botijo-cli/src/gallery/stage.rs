use std::time::Duration;

use botijo::Options;
use botijo_ratatui::{Botijo, BotijoState};
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Position, Rect},
    style::Style,
    text::Line,
    widgets::{StatefulWidget, Widget},
};

/// The smallest place for a bot with its name under it.
const SMALLEST: [u16; 2] = [10, 5];
/// And the largest, so that a large screen has more of them instead.
const LARGEST: [u16; 2] = [22, 11];

/// Many bots in rows and columns, with something written under each one.
#[derive(Debug, Default)]
pub(super) struct Stage {
    bots: Vec<(String, BotijoState)>,
    /// Where each one is, with its name.
    places: Vec<Rect>,
    columns: usize,
}

/// The size of the places of a grid that has room for some bots, and how many
/// columns it has.
fn grid(area: Rect, count: usize) -> ([u16; 2], usize) {
    let fits = |[width, height]: [u16; 2]| {
        usize::from(area.width / width) * usize::from(area.height / height) >= count
    };
    let size = (SMALLEST[1]..=LARGEST[1])
        .rev()
        .map(|height| [(height - 1) * 2 + 2, height])
        .find(|size| fits(*size))
        .unwrap_or(SMALLEST);

    (size, usize::from(area.width / size[0]).max(1))
}

impl Stage {
    /// How many bots fit in an area.
    pub(super) fn room_in(area: Rect) -> usize {
        usize::from(area.width / SMALLEST[0]) * usize::from(area.height / SMALLEST[1])
    }

    /// Changes who is there and what they do. Those that stay find their own way
    /// to their new look.
    pub(super) fn cast(&mut self, bots: Vec<(String, Options)>) {
        self.bots.truncate(bots.len());

        for (at, (title, options)) in bots.into_iter().enumerate() {
            match self.bots.get_mut(at) {
                Some((name, bot)) => {
                    *name = title;
                    bot.update(options);
                }
                None => self.bots.push((title, BotijoState::new(options))),
            }
        }
    }

    pub(super) fn draw(
        &mut self,
        area: Rect,
        buffer: &mut Buffer,
        widget: &Botijo,
        chosen: usize,
        accent: Style,
    ) {
        let ([width, height], columns) = grid(area, self.bots.len());
        let lines = self.bots.len().div_ceil(columns);
        let left = area.x + area.width.saturating_sub(width * columns as u16) / 2;
        let top = area.y + area.height.saturating_sub(height * lines as u16) / 2;

        self.columns = columns;
        self.places.clear();

        for (at, (title, bot)) in self.bots.iter_mut().enumerate() {
            let place = Rect {
                x: left + (at % columns) as u16 * width,
                y: top + (at / columns) as u16 * height,
                width,
                height,
            };
            let face = Rect { x: place.x + 1, width: width - 2, height: height - 1, ..place };
            let name = Rect { y: face.bottom(), height: 1, ..place }.intersection(area);
            let style = if at == chosen { accent } else { Style::new() };

            self.places.push(place);

            if place.bottom() <= area.bottom() {
                widget.render(face.intersection(area), buffer, bot);
                Line::styled(format!(" {title} "), style)
                    .alignment(Alignment::Center)
                    .render(name, buffer);
            }
        }
    }

    pub(super) fn advance(&mut self, elapsed: Duration) -> bool {
        self.bots.iter_mut().fold(false, |has_news, (_, bot)| bot.advance(elapsed) | has_news)
    }

    /// How many steps there are to the bot above or below.
    pub(super) fn columns(&self) -> isize {
        self.columns.max(1).cast_signed()
    }

    /// Which bot is at a place of the screen.
    pub(super) fn at(&self, place: Position) -> Option<usize> {
        self.places.iter().position(|area| area.contains(place))
    }

    pub(super) fn bots(&mut self) -> impl Iterator<Item = &mut BotijoState> {
        self.bots.iter_mut().map(|(_, bot)| bot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_fit_all_the_states_in_a_common_terminal() {
        let area = Rect::new(0, 0, 80, 21);
        let ([width, height], columns) = grid(area, 25);

        assert!(columns * usize::from(width) <= 80);
        assert!(25_usize.div_ceil(columns) * usize::from(height) <= 21);
    }

    #[test]
    fn should_make_them_larger_where_there_is_room() {
        let ([small, _], _) = grid(Rect::new(0, 0, 80, 21), 25);
        let ([large, _], _) = grid(Rect::new(0, 0, 200, 50), 25);

        assert!(large > small);
    }

    #[test]
    fn should_survive_a_tiny_terminal() {
        let mut stage = Stage::default();
        let mut buffer = Buffer::empty(Rect::new(0, 0, 3, 2));

        stage.cast(vec![("ada".to_owned(), Options::new("ada"))]);
        stage.draw(buffer.area, &mut buffer, &Botijo::new(), 0, Style::new());
        assert_eq!(stage.at(Position::new(50, 50)), None);
    }
}
