use botijo::Options;
use gpui::{
    App, Div, ElementId, InteractiveElement, Interactivity, IntoElement, ParentElement as _,
    Pixels, Point, RenderOnce, Stateful, StatefulInteractiveElement, StyleRefinement, Styled,
    Window, div,
};

use crate::{
    paint::canvas_of,
    view::{BotijoView, side_of},
};

/// A living bot, as one more element. See [`botijo()`].
#[derive(IntoElement)]
pub struct Botijo {
    id: ElementId,
    options: Options,
    target: Option<Point<Pixels>>,
    base: Stateful<Div>,
}

/// Puts a living bot in the tree. gpui keeps it alive for as long as there is
/// one with that id, so it goes from one thing to the next on its own when its
/// options change.
///
/// It takes the size of its options, unless a style gives it another one: then
/// it fills its box.
///
/// ```
/// use botijo_gpui::{Options, State, botijo};
/// use gpui::{IntoElement, prelude::*};
///
/// fn avatar(is_busy: bool) -> impl IntoElement {
///     let state = if is_busy { State::Working } else { State::Idle };
///
///     botijo("ada", Options::new("ada").state(state).size(32.0))
///         .cursor_pointer()
///         .on_click(|_, _, _| println!("Hello, Ada"))
/// }
/// ```
pub fn botijo(id: impl Into<ElementId>, options: impl Into<Options>) -> Botijo {
    let id = id.into();
    let options = options.into();
    let base = div().id(id.clone()).flex_none().size(side_of(&options));

    Botijo { id, options, target: None, base }
}

impl Botijo {
    /// Looks at a point of the window, whatever its options say.
    pub fn look_at(mut self, point: impl Into<Option<Point<Pixels>>>) -> Self {
        self.target = point.into();
        self
    }
}

impl RenderOnce for Botijo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, options, target, base } = self;
        let view = window.use_keyed_state(id, cx, |_, cx| BotijoView::new(options.clone(), cx));

        view.update(cx, |view, cx| {
            view.set_options(options, cx);
            view.look_at(target, cx);
        });

        base.child(canvas_of(view))
    }
}

impl Styled for Botijo {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl InteractiveElement for Botijo {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for Botijo {}
