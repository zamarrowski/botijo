use crate::svg::nodes::{attrs, tag};

/// Two drawings in one: whoever prefers reduced motion sees the still one. It
/// is hidden twice, because some programs leave styles out.
pub(super) fn calm_markup(id: &str, moving: &str, still: &str) -> String {
    let style = format!(
        ".{id}-s{{display:none}}@media(prefers-reduced-motion:reduce)\
         {{.{id}-s{{display:inline}}.{id}-m{{display:none}}}}"
    );

    [
        tag("style", &[], &style),
        tag("g", &attrs!["class" => format!("{id}-m")], moving),
        tag("g", &attrs!["class" => format!("{id}-s"), "display" => "none"], still),
    ]
    .concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_hide_the_still_one_even_without_styles() {
        assert_eq!(
            calm_markup("id", "a", "b"),
            "<style>.id-s{display:none}@media(prefers-reduced-motion:reduce)\
             {.id-s{display:inline}.id-m{display:none}}</style>\
             <g class=\"id-m\">a</g><g class=\"id-s\" display=\"none\">b</g>"
        );
    }
}
