use super::{
    movement::{Movement, Placement, movement_of},
    outline::{Outline, mix_outlines, read_from},
    seam::close_loop,
    start::start_of,
};
use crate::core::{
    geometry::{TAU, lerp, mix_points, whole},
    matrix::middle_of,
};

/// Gets to its place by the shortest turn.
fn mix_placements(from: &Placement, to: &Placement, amount: f64) -> Placement {
    let laps = whole((from.turn - to.turn) / TAU) * TAU;

    Placement {
        spot: mix_points(from.spot, to.spot, amount),
        turn: lerp(from.turn - laps, to.turn, amount),
        skew: lerp(from.skew, to.skew, amount),
        stretch: mix_points(from.stretch, to.stretch, amount),
    }
}

/// What is hidden waits where it was, too small to be seen.
fn shown_of(outlines: &[&[[f64; 2]]]) -> Vec<Outline> {
    let first = outlines.iter().find(|outline| !outline.is_empty());
    let mut shown = first.map_or_else(Vec::new, |outline| outline.to_vec());

    outlines
        .iter()
        .map(|outline| {
            shown = match outline {
                [] => vec![middle_of(&shown); shown.len()],
                _ => outline.to_vec(),
            };

            shown.clone()
        })
        .collect()
}

/// How an outline moves in a loop. The frames after the last one close it. A
/// body that rolls ends up looking the same, but with its points elsewhere.
pub(super) fn movement_loop(outlines: &[&[[f64; 2]]], last: usize, rolls: bool) -> Movement {
    let mut shown = shown_of(outlines);
    let start = if rolls { start_of(&shown[last], &shown[0]) } else { 0 };
    let tail: Vec<Outline> =
        shown[last..].iter().map(|outline| read_from(outline, start)).collect();
    let end = last + 1;

    shown.truncate(end);
    shown.extend(tail);

    let Movement { mut placements, mut shapes } = movement_of(&shown);
    let (frames, tail) = placements.split_at_mut(end);

    close_loop(frames, tail, mix_placements);
    placements.truncate(end);

    if shapes.len() > 1 {
        let (frames, tail) = shapes.split_at_mut(end);

        close_loop(frames, tail, mix_outlines);
        shapes.truncate(end);
    }

    Movement { placements, shapes }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COUNT: u32 = 24;
    const LAST: u32 = 10;
    const SEAM: u32 = 4;

    fn gear(turn: f64, teeth: f64, bend: f64) -> Outline {
        (0..COUNT)
            .map(|index| {
                let angle = f64::from(index) / f64::from(COUNT) * TAU;
                let radius = 40.0 + (angle * teeth).cos() * 6.0 + angle.cos() * bend;

                [50.0 + (angle + turn).cos() * radius, 50.0 + (angle + turn).sin() * radius]
            })
            .collect()
    }

    fn film(rolls: bool, outline_at: impl Fn(u32) -> Outline) -> Movement {
        let outlines: Vec<Outline> = (0..=LAST + SEAM).map(outline_at).collect();
        let outlines: Vec<&[[f64; 2]]> = outlines.iter().map(Vec::as_slice).collect();

        movement_loop(&outlines, LAST as usize, rolls)
    }

    #[track_caller]
    fn assert_near(value: f64, goal: f64) {
        assert!((value - goal).abs() < 0.005, "{value} is not {goal}");
    }

    #[test]
    fn should_end_a_roll_on_another_side_that_looks_the_same() {
        let progress = |frame: u32| f64::from(frame.min(LAST)) / f64::from(LAST);
        let roll = film(true, |frame| gear(progress(frame) * TAU / 4.0, 4.0, 0.0));
        let turns: Vec<f64> = roll.placements.iter().map(|place| place.turn).collect();

        assert_eq!((roll.shapes.len(), turns.len()), (1, LAST as usize + 1));
        assert_near(turns[0], 0.0);
        assert_near(turns[LAST as usize], TAU / 4.0);
        assert!(turns.is_sorted(), "{turns:?} goes back");
    }

    #[test]
    fn should_end_whole_turns_away_from_where_it_starts() {
        let laps = |frame: u32| f64::from(frame) / f64::from(LAST) * 1.1;
        let spin = film(false, |frame| gear(laps(frame) * TAU, 3.0, 0.0));
        let turn =
            |frame: u32| (spin.placements[frame as usize].turn - spin.placements[0].turn) / TAU;

        assert_eq!(spin.shapes.len(), 1);
        assert_near(turn(LAST), 1.0);
        assert_near(turn(SEAM), laps(SEAM) - 0.1);
    }

    #[test]
    fn should_close_an_outline_that_bends() {
        let Movement { shapes, .. } = film(false, |frame| gear(0.0, 3.0, f64::from(frame)));

        assert_eq!(shapes.len(), LAST as usize + 1);
        assert_near(shapes[0][0][0], shapes[LAST as usize][0][0]);
    }

    #[test]
    fn should_leave_what_is_hidden_in_its_place_out_of_sight() {
        let visit = film(false, |frame| match frame {
            5..=7 => gear(0.0, 4.0, 0.0),
            _ => Vec::new(),
        });

        assert_eq!(visit.placements.iter().filter(|place| place.stretch[0] > 0.5).count(), 3);

        for place in &visit.placements {
            assert_near(place.spot[0], 50.0);
        }
    }
}
