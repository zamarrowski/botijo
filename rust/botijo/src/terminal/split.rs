use std::array;

/// A colour, from 0 to 1.
pub(super) type Shade = [f32; 3];

/// The most dots that a cell has.
pub(super) const MOST: usize = 8;

/// A cell with two colours: the one of the dots that are filled, and the one
/// behind them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Split {
    /// Which dots are filled. Each bit is one of them.
    pub(super) filled: u8,
    pub(super) front: Option<Shade>,
    /// Without one, whatever was behind has to stay.
    pub(super) back: Option<Shade>,
}

/// Colours that are closer than this are the same for anyone.
const SAME: f32 = 1.5 / 255.0;

fn sum(one: Shade, other: Shade) -> Shade {
    array::from_fn(|channel| one[channel] + other[channel])
}

fn difference(one: Shade, other: Shade) -> Shade {
    array::from_fn(|channel| one[channel] - other[channel])
}

fn dot(one: Shade, other: Shade) -> f32 {
    one.iter().zip(other).map(|(one, other)| one * other).sum()
}

/// The average of some dots.
fn average(shades: impl Iterator<Item = Shade>) -> Option<Shade> {
    let (total, count) =
        shades.fold(([0.0; 3], 0.0), |(total, count), shade| (sum(total, shade), count + 1.0));

    (count > 0.0).then(|| total.map(|value| value / count))
}

/// The dots that pass a test, as bits.
fn mask_of(dots: &[Option<Shade>], test: impl Fn(&Option<Shade>) -> bool) -> u8 {
    dots.iter().enumerate().filter(|(_, dot)| test(dot)).fold(0, |mask, (at, _)| mask | 1 << at)
}

/// Dots in order, from one end to the other of the direction in which their
/// colours change the most.
fn sorted(colors: &[Shade]) -> ([usize; MOST], Shade) {
    let count = colors.len();
    let middle = colors.iter().copied().fold([0.0; 3], sum).map(|total| total / count as f32);
    let spread: [Shade; 3] = array::from_fn(|row| {
        colors.iter().fold([0.0; 3], |total, color| {
            let away = difference(*color, middle);

            sum(total, away.map(|value| value * away[row]))
        })
    });
    let main = (0..3).max_by(|one, other| spread[*one][*one].total_cmp(&spread[*other][*other]));
    let direction = spread[main.unwrap_or(0)];
    let mut order: [usize; MOST] = array::from_fn(|at| at);

    order[..count].sort_by(|one, other| {
        dot(colors[*one], direction).total_cmp(&dot(colors[*other], direction))
    });

    (order, middle)
}

/// The two groups of dots whose colours are closest to those of each group.
fn best_split(colors: &[Shade]) -> u8 {
    let (order, middle) = sorted(colors);
    let mut below = [0.0; 3];
    let mut mask = 0;
    let mut best = (0.0, 0);

    for (done, at) in order[..colors.len().saturating_sub(1)].iter().enumerate() {
        below = sum(below, difference(colors[*at], middle));
        mask |= 1 << at;

        let count = (done + 1) as f32;
        let gain = dot(below, below) * (1.0 / count + 1.0 / (colors.len() as f32 - count));

        if gain > best.0 {
            best = (gain, mask);
        }
    }

    best.1
}

impl Split {
    /// Picks the dots to fill and both colours, so that the cell looks as close
    /// as it can to its dots. Some may have nothing to show. If the colour that
    /// is behind them, the `ground`, is known, they can be mixed with the rest.
    /// Dots in `marks` are kept apart from all others.
    pub(super) fn of(dots: &[Option<Shade>], ground: Option<Shade>, marks: u8) -> Self {
        let all = mask_of(dots, |_| true);
        let empty = mask_of(dots, Option::is_none);

        if empty == all {
            return Self { filled: 0, front: None, back: None };
        }

        let filled = match (marks, empty, ground) {
            (0, 0, _) | (0, _, Some(_)) => {
                let mut colors = [[0.0; 3]; MOST];

                for (color, dot) in colors.iter_mut().zip(dots) {
                    *color = dot.or(ground).unwrap_or_default();
                }

                best_split(&colors[..dots.len().min(MOST)])
            }
            (0, _, None) => all & !empty,
            _ => marks,
        };
        let of_group = |mask: u8| {
            let group = dots.iter().enumerate().filter(|(at, _)| mask >> at & 1 == 1);
            let is_mostly_empty = (mask & empty).count_ones() * 2 > mask.count_ones();

            match ground {
                _ if mask & !empty == 0 || is_mostly_empty => None,
                _ => average(group.filter_map(|(_, dot)| dot.or(ground))),
            }
        };

        Self { filled, front: of_group(filled), back: of_group(all & !filled) }.tidy(all)
    }

    /// Uses a single colour where there is no need for two, and the top half
    /// rather than the bottom one.
    fn tidy(self, all: u8) -> Self {
        let Self { filled, front, back } = self;

        match (front, back) {
            (Some(one), Some(other))
                if difference(one, other).iter().all(|channel| channel.abs() < SAME) =>
            {
                Self { filled: 0, front: None, back }
            }
            (None, Some(_)) if filled != 0 => {
                Self { filled: all & !filled, front: back, back: None }
            }
            (None, _) => Self { filled: 0, front: None, back },
            (Some(_), None) if filled == all => Self { filled: 0, front: None, back: front },
            (Some(_), Some(_)) if filled & 1 == 0 => {
                Self { filled: all & !filled, front: back, back: front }
            }
            _ => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Shade = [1.0, 0.0, 0.0];
    const DARK: Shade = [0.1, 0.0, 0.0];
    const BLUE: Shade = [0.0, 0.0, 1.0];

    fn split(dots: &[Shade], marks: u8) -> Split {
        Split::of(&dots.iter().copied().map(Some).collect::<Vec<_>>(), None, marks)
    }

    #[test]
    fn should_tell_apart_two_colours() {
        let split = split(&[RED, BLUE, BLUE, RED], 0);

        assert_eq!(split, Split { filled: 0b1001, front: Some(RED), back: Some(BLUE) });
    }

    #[test]
    fn should_group_the_colours_that_are_closest() {
        let split = split(&[DARK, RED, [0.9, 0.1, 0.0], RED, RED, RED, RED, RED], 0);

        assert_eq!((split.filled, split.front), (0b1, Some(DARK)));
    }

    #[test]
    fn should_use_one_colour_when_that_is_all_there_is() {
        assert_eq!(split(&[RED; 4], 0), Split { filled: 0, front: None, back: Some(RED) });
        assert_eq!(
            Split::of(&[None; 4], Some(BLUE), 0),
            Split { filled: 0, front: None, back: None }
        );
    }

    #[test]
    fn should_leave_what_is_empty_as_it_was() {
        let dots = [None, Some(RED), None, Some(RED)];

        for ground in [None, Some(BLUE)] {
            let split = Split::of(&dots, ground, 0);

            assert_eq!(split, Split { filled: 0b1010, front: Some(RED), back: None });
        }
    }

    #[test]
    fn should_mix_the_edge_with_what_is_known_to_be_behind() {
        let edge = [0.2, 0.0, 0.8];
        let dots = [None, Some(edge), Some(RED), Some(RED)];
        let blind = Split::of(&dots, None, 0);
        let seeing = Split::of(&dots, Some(BLUE), 0);

        assert_eq!((blind.filled, blind.back), (0b1110, None));
        assert_eq!(seeing.filled, 0b0011);
        assert_eq!((seeing.front, seeing.back), (Some([0.1, 0.0, 0.9]), Some(RED)));
    }

    #[test]
    fn should_keep_the_marks_whatever_the_colours() {
        let inside = split(&[DARK, RED, BLUE, BLUE], 0b1);

        assert_eq!((inside.filled, inside.front), (0b1, Some(DARK)));

        let edge = Split::of(&[Some(DARK), Some(RED), Some(RED), None], None, 0b1);

        assert_eq!(edge, Split { filled: 0b1, front: Some(DARK), back: Some(RED) });
    }
}
