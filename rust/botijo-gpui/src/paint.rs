use std::rc::Rc;

use gpui::{
    App, Bounds, Canvas, DispatchPhase, Entity, Hitbox, HitboxBehavior, MouseButton,
    MouseDownEvent, MouseEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, Pixels, Styled as _,
    Window, canvas,
};

use crate::{
    place::Place,
    print::Print,
    view::{BotijoView, MARGIN, Touch},
};

/// A bot that is on the screen, for the listeners of the frame that shows it.
/// They live as long as the frame does, and so does whatever it shows.
#[derive(Clone)]
struct Presence {
    view: Entity<BotijoView>,
    place: Place,
    hitbox: Hitbox,
    _print: Option<Rc<Print>>,
}

/// Where a bot is painted. It fills whatever it is in, and its jumps go beyond.
pub(crate) fn canvas_of(view: Entity<BotijoView>) -> Canvas<Hitbox> {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, cx| {
            let place = Place::within(bounds, window.scale_factor());

            if place.side() == 0 || !is_in_sight(bounds, window) {
                view.update(cx, |view, _| view.hide(window));

                return;
            }

            let print = view.update(cx, |view, cx| view.pose(place, &hitbox, window, cx));

            if let Some(print) = &print {
                print.paint(place, window);
            }

            let is_keen = view.read(cx).listens();

            Presence { view, place, hitbox, _print: print }.listen(is_keen, window);
        },
    )
    .size_full()
}

fn is_in_sight(bounds: Bounds<Pixels>, window: &Window) -> bool {
    let margin = bounds.size.width.min(bounds.size.height) * MARGIN as f32;

    window.content_mask().bounds.intersects(&bounds.dilate(margin))
}

impl Presence {
    fn listen(&self, is_keen: bool, window: &mut Window) {
        self.hear(window, |_: &MouseExitEvent| Some(Touch::Leave));

        if is_keen {
            self.hear(window, |_: &MouseMoveEvent| Some(Touch::Move));
            self.hear(window, |event: &MouseDownEvent| {
                (event.button == MouseButton::Left).then_some(Touch::Press)
            });
            self.hear(window, |event: &MouseUpEvent| {
                (event.button == MouseButton::Left).then_some(Touch::Release)
            });
        }
    }

    /// It listens before anyone else and keeps nothing for itself, so the app
    /// gets everything as if it was not there.
    fn hear<E: MouseEvent>(
        &self,
        window: &mut Window,
        touch_of: impl Fn(&E) -> Option<Touch> + 'static,
    ) {
        let presence = self.clone();

        window.on_mouse_event(move |event: &E, phase, window, cx| {
            if phase == DispatchPhase::Capture
                && let Some(touch) = touch_of(event)
            {
                presence.tell(touch, window, cx);
            }
        });
    }

    fn tell(&self, touch: Touch, window: &mut Window, cx: &mut App) {
        self.view.update(cx, |view, cx| {
            if view.is_in(self.place) {
                view.feel(touch, &self.hitbox, window, cx);
            }
        });
    }
}
