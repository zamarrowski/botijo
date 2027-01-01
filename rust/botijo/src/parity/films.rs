//! Films have to play the same on both versions, moment by moment.

use super::{fixtures, options_in};
use crate::{
    film::player::{Node, numbers_in},
    record,
};

/// Numbers have two decimals at most. The sine of a number can differ in its
/// last bit from that of the web, and now and then that changes a rounding.
const TOLERANCE: f64 = 0.011;

/// Ids depend on every digit of a drawing. Without them, a digit that differs
/// is only that.
fn without_ids(svg: &str) -> String {
    let (_, rest) = svg.split_once(" id=\"").expect("an id");

    svg.replace(rest.split('-').next().expect("an id with a name"), "id")
}

/// What is left of a text without its numbers, and what separates them.
fn words_in(text: &str) -> String {
    text.chars().filter(|char| !matches!(char, '0'..='9' | '.' | '-' | ' ')).collect()
}

fn are_near(ours: &[f64], theirs: &[f64]) -> bool {
    ours.len() == theirs.len()
        && ours.iter().zip(theirs).all(|(ours, theirs)| (ours - theirs).abs() <= TOLERANCE)
}

/// Animations are worth the same at every keyframe of both. When two frames
/// are just as good as a keyframe, each version can choose its own.
fn play_alike(ours: &Node, theirs: &Node) -> bool {
    [ours, theirs]
        .iter()
        .flat_map(|node| numbers_in(node.attr("keyTimes").unwrap_or_default()))
        .all(|time| are_near(&ours.value_at(time), &theirs.value_at(time)))
}

#[track_caller]
fn assert_same_film(ours: &Node, theirs: &Node, what: &str) {
    let names =
        |node: &Node| node.attrs.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(" ");

    assert_eq!((ours.name, names(ours)), (theirs.name, names(theirs)), "{what}");
    assert_eq!(ours.children.len(), theirs.children.len(), "inside of {} of {what}", ours.name);
    assert!(play_alike(ours, theirs), "{what}\n  ours: {ours:?}\ntheirs: {theirs:?}");

    for ((name, our), (_, their)) in ours.attrs.iter().zip(&theirs.attrs) {
        let is_same =
            words_in(our) == words_in(their) && are_near(&numbers_in(our), &numbers_in(their));

        assert!(
            is_same || ["keyTimes", "values"].contains(name),
            "{name} of {} of {what}\n  ours: {our}\ntheirs: {their}",
            ours.name
        );
    }

    for (ours, theirs) in ours.children.iter().zip(&theirs.children) {
        assert_same_film(ours, theirs, what);
    }
}

#[test]
fn should_play_the_same_films() {
    for entry in fixtures("films") {
        let theirs = entry["svg"].as_str().expect("an SVG");
        let [ours, theirs] = [&record(&options_in(&entry)), theirs].map(without_ids);

        assert_same_film(&Node::read(&ours), &Node::read(&theirs), &entry["options"].to_string());
    }
}

/// With its ids, which are a hash of the rest.
#[test]
fn should_write_most_films_byte_for_byte() {
    let entries = fixtures("films");
    let same = entries
        .iter()
        .filter(|entry| entry["svg"].as_str() == Some(&record(&options_in(entry))))
        .count();

    assert!(same * 2 > entries.len(), "only {same} of {}", entries.len());
}
