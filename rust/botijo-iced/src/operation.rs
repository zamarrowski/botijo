use std::{any::Any, cell::RefCell, sync::Arc};

use botijo::GestureSpec;
use iced_core::{
    Rectangle,
    widget::{Id, Operation},
};
use iced_runtime::{
    Action, Task,
    task::{effect, widget as operate},
    window,
};

use crate::actor::Part;

struct Play {
    id: Id,
    gesture: Arc<GestureSpec>,
}

impl<T> Operation<T> for Play {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }

    fn custom(&mut self, id: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if id == Some(&self.id)
            && let Some(part) = state.downcast_mut::<RefCell<Part>>()
            && let Some(actor) = part.get_mut().actor()
        {
            actor.bot().play(Arc::clone(&self.gesture));
        }
    }
}

/// Makes the bot with that [`id`](crate::Botijo::id) play a one-off gesture on
/// top of what it is doing. It is a [`Gesture`](crate::Gesture) or a
/// [`GestureSpec`] of your own.
///
/// ```
/// use botijo_iced::{Gesture, play};
/// use iced::Task;
///
/// enum Message {
///     Saved,
/// }
///
/// fn update(_: &mut (), message: Message) -> Task<Message> {
///     match message {
///         Message::Saved => play("ada", Gesture::Nod),
///     }
/// }
/// # let _ = (update, Message::Saved);
/// ```
///
/// Nothing happens if the bot is out of sight.
pub fn play<T>(id: impl Into<Id>, gesture: impl Into<Arc<GestureSpec>>) -> Task<T>
where
    T: Send + 'static,
{
    // A bot that was still needs someone to ask for the next frame.
    let wake = effect(Action::Window(window::Action::RedrawAll));

    operate(Play { id: id.into(), gesture: gesture.into() }).chain(wake)
}
