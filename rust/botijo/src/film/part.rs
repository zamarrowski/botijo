use crate::svg::nodes::{Attrs, Value};

/// What a part of the drawing starts as, and what happens to it from there.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Part {
    pub(super) attrs: Attrs,
    pub(super) animations: String,
}

impl Part {
    /// One that nothing ever happens to.
    pub(super) fn still(attrs: impl Into<Attrs>) -> Self {
        Self { attrs: attrs.into(), animations: String::new() }
    }

    pub(super) fn new(
        attribute: &'static str,
        value: impl Into<Value>,
        animations: String,
    ) -> Self {
        Self { attrs: vec![(attribute, value.into())], animations }
    }

    /// The same part, with something else that happens to it.
    pub(super) fn and(mut self, other: Self) -> Self {
        self.attrs.extend(other.attrs);
        self.animations.push_str(&other.animations);
        self
    }
}
