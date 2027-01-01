//! Bots that play by themselves in an SVG file, without scripts.

mod body;
mod calm;
mod keyframes;
mod loops;
mod markup;
mod movement;
mod movement_loop;
mod outline;
mod outline_part;
mod part;
#[cfg(test)]
pub(crate) mod player;
mod seam;
mod shoot;
mod short;
mod start;
mod straight;
#[cfg(test)]
mod tests;
mod track;
mod transforms;
mod values;
mod written_part;

use crate::{
    core::geometry::clamp,
    drawing::Drawing,
    options::Options,
    svg::{
        document::{coordinates_of, signed, still_image, svg_markup},
        nodes::PLACEHOLDER,
    },
};
use calm::calm_markup;
use loops::routine_of;
use markup::{animate, film_markup};
use shoot::{Film, shoot};

const SLOWEST: f64 = 0.1;
const FASTEST: f64 = 4.0;

/// Films a bot doing what it does in its state.
fn film_of(options: &Options) -> Film {
    let film = shoot(options, &routine_of(options));

    Film { seconds: film.seconds / clamp(options.speed, SLOWEST, FASTEST), ..film }
}

/// A still with ids of its own, since they stop working once it is hidden.
fn understudy_of(markup: &str) -> String {
    animate(&markup.replace(PLACEHOLDER, &format!("{PLACEHOLDER}s")), |_| "")
}

/// Draws a bot as an SVG that moves by itself, for an `<img>` or anywhere else
/// without scripts. It plays its state in a loop, at the
/// [`speed`](Options::speed) you say, and holds still for whoever prefers
/// reduced motion.
///
/// ```
/// use botijo::{Options, State, record};
///
/// let svg = record(&Options::new("ada").state(State::Love));
///
/// assert!(svg.contains("<animateTransform"));
/// ```
pub fn record(options: &Options) -> String {
    let drawing = Drawing::still(options);

    if options.speed.is_nan() || options.speed <= 0.0 {
        return drawing.svg();
    }

    let film = film_of(options);
    let (still, room) = still_image(&drawing);
    let markup = calm_markup(PLACEHOLDER, &film_markup(&film), &understudy_of(&still));
    let way = film
        .frames
        .iter()
        .flat_map(|frame| coordinates_of(frame, &film.rig, frame.outline("skin").iter().copied()));

    svg_markup(&drawing, &signed(&markup, 'f'), way.chain(room))
}
