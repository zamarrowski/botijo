//! Plays what films write, as a browser would. Only for tests.

use super::values::Values;
use crate::core::geometry::{Point, lerp};

/// A tag, with everything that is inside of it.
#[derive(Debug, Default)]
pub(crate) struct Node<'a> {
    pub(crate) name: &'a str,
    pub(crate) attrs: Vec<(&'a str, &'a str)>,
    pub(crate) children: Vec<Self>,
}

impl<'a> Node<'a> {
    /// Reads some markup. It has to be well written.
    pub(crate) fn read(markup: &'a str) -> Self {
        let mut open = vec![Self::default()];

        for piece in markup.split('<').skip(1) {
            let (tag, _) = piece.split_once('>').expect("a tag that ends");
            let closes = tag.strip_prefix('/');

            if closes.is_none() {
                open.push(Self::begin(tag.trim_end_matches('/')));
            }

            if closes.is_some() || tag.ends_with('/') {
                let node = open.pop().expect("a tag to close");
                let is_it = closes.is_none_or(|name| name == node.name);

                assert!(is_it, "tags close in the order they were opened");
                open.last_mut().expect("somewhere to be").children.push(node);
            }
        }

        assert_eq!(open.len(), 1, "every tag closes");
        open.remove(0)
    }

    fn begin(tag: &'a str) -> Self {
        let (name, rest) = tag.split_once(' ').unwrap_or((tag, ""));
        let pieces: Vec<&str> = rest.split('"').collect();
        let attrs = pieces.as_chunks().0.iter().map(|[name, value]| {
            (name.trim_start().strip_suffix('=').expect("an attribute with a value"), *value)
        });

        Self { name, attrs: attrs.collect(), children: Vec::new() }
    }

    pub(crate) fn attr(&self, name: &str) -> Option<&'a str> {
        self.attrs.iter().find(|(other, _)| *other == name).map(|(_, value)| *value)
    }

    /// Whether what an attribute says ends like that. Ids do.
    pub(crate) fn has(&self, name: &str, end: &str) -> bool {
        self.attr(name).is_some_and(|value| value.ends_with(end))
    }

    /// Itself and all that is inside, in the order they are written.
    pub(crate) fn all(&self) -> Vec<&Self> {
        let inside = self.children.iter().flat_map(Self::all);

        std::iter::once(self).chain(inside).collect()
    }

    pub(crate) fn find(&self, is_it: impl Fn(&Self) -> bool) -> &Self {
        self.all().into_iter().find(|node| is_it(node)).expect("something like that")
    }

    /// The tag that has another one right inside.
    pub(crate) fn around(&self, is_it: impl Fn(&Self) -> bool) -> &Self {
        self.find(|node| node.children.iter().any(&is_it))
    }

    pub(crate) fn named(&self, name: &str) -> Vec<&Self> {
        self.all().into_iter().filter(|node| node.name == name).collect()
    }
}

pub(crate) fn numbers_in(text: &str) -> Vec<f64> {
    Values::parse(text).numbers
}

/// Where the curves of a path end. It only knows how films write theirs.
pub(super) fn stops_in(path: &str) -> Vec<Point> {
    stops_of(&numbers_in(path))
}

fn stops_of(numbers: &[f64]) -> Vec<Point> {
    let mut at = [numbers[0], numbers[1]];
    let mut stops = vec![at];

    for [x, y] in numbers[4..].as_chunks().0 {
        at = [at[0] + x, at[1] + y];
        stops.push(at);
    }

    stops
}

/// A kind of transform, and what it says.
type Step<'a> = (&'a str, Vec<f64>);

/// Where the last of some transforms takes a point, and then the ones before.
fn follow(steps: &[Step], spot: Point) -> Point {
    steps.iter().rev().fold(spot, |[x, y], (kind, numbers)| match (*kind, numbers.as_slice()) {
        ("translate", [across, down]) => [x + across, y + down],
        ("scale", [across, down]) => [x * across, y * down],
        ("skewX", [angle]) => [x + y * angle.to_radians().tan(), y],
        ("rotate", [angle]) => {
            let (sin, cos) = angle.to_radians().sin_cos();

            [x * cos - y * sin, x * sin + y * cos]
        }
        other => panic!("{other:?} is not a transform"),
    })
}

/// At some point of the loop, from 0 to 1.
impl<'a> Node<'a> {
    /// What an animation is worth.
    pub(crate) fn value_at(&self, progress: f64) -> Vec<f64> {
        let list = |name| self.attr(name).expect("a list").split(';');
        let times: Vec<f64> = list("keyTimes").map(|time| time.parse().expect("a time")).collect();
        let next = times.iter().position(|time| *time >= progress).unwrap_or(1).max(1);
        let amount = (progress - times[next - 1]) / (times[next] - times[next - 1]);
        let [from, to] = [next - 1, next].map(|at| list("values").nth(at).expect("a value"));
        let pairs = numbers_in(from).into_iter().zip(numbers_in(to));

        pairs.map(|(from, to)| lerp(from, to, amount)).collect()
    }

    /// What the numbers of an attribute are worth.
    pub(crate) fn numbers_at(&self, attribute: &str, progress: f64) -> Vec<f64> {
        let animation =
            self.children.iter().find(|child| child.attr("attributeName") == Some(attribute));

        match animation {
            Some(animation) => animation.value_at(progress),
            None => numbers_in(self.attr(attribute).expect("an attribute")),
        }
    }

    fn steps_at(&self, attribute: &str, progress: f64) -> Vec<Step<'a>> {
        let moves: Vec<Step> = self
            .children
            .iter()
            .filter(|child| child.name == "animateTransform")
            .map(|child| (child.attr("type").expect("a transform"), child.value_at(progress)))
            .collect();

        if moves.is_empty() {
            let written = self.attr(attribute).unwrap_or_default().split(')');

            return written
                .filter_map(|step| step.trim_start().split_once('('))
                .map(|(kind, numbers)| (kind, numbers_in(numbers)))
                .collect();
        }

        moves
    }

    /// Where its transforms take a point.
    pub(crate) fn place_at(&self, attribute: &str, progress: f64, spot: Point) -> Point {
        follow(&self.steps_at(attribute, progress), spot)
    }

    /// Where the curves of its path end, once `place` has taken them there.
    pub(crate) fn stops_at(&self, place: &Self, progress: f64) -> Vec<Point> {
        let steps = place.steps_at("transform", progress);
        let stops = stops_of(&self.numbers_at("d", progress));

        stops.into_iter().map(|stop| follow(&steps, stop)).collect()
    }
}
