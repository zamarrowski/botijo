use std::fmt;

/// A name that is not one of those a [`State`](crate::State), a
/// [`Shape`](crate::Shape) or any other list has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownName {
    /// What it was meant to be, such as `state`.
    pub kind: &'static str,
    /// The text that was read.
    pub name: String,
}

impl fmt::Display for UnknownName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "there is no {} called \"{}\"", self.kind, self.name)
    }
}

impl std::error::Error for UnknownName {}

/// An enum whose values are written as they are on the web.
macro_rules! named {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident ($kind:literal) {
            $($(#[$doc:meta])* $variant:ident = $text:literal),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        $vis enum $name {
            $(
                $(#[$doc])*
                #[cfg_attr(feature = "serde", serde(rename = $text))]
                $variant,
            )*
        }

        impl $name {
            /// Every value there is, in the order of the documentation.
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];

            /// How it is written, here and on the web.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $text),*
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.pad(self.name())
            }
        }

        impl std::str::FromStr for $name {
            type Err = $crate::names::UnknownName;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                Self::ALL.iter().copied().find(|value| value.name() == text).ok_or_else(|| {
                    $crate::names::UnknownName { kind: $kind, name: text.to_owned() }
                })
            }
        }
    };
}

pub(crate) use named;
