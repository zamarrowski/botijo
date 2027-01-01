use std::ops::{Index, IndexMut};

use crate::{core::geometry::is_sound, names::named};

macro_rules! channels {
    ($($(#[$doc:meta])* $field:ident $variant:ident $text:literal $rest:literal;)*) => {
        /// Everything that can move in a bot. Distances are in units of its
        /// 100 × 100 canvas and angles in radians, unless said otherwise. Each
        /// channel follows its target through its own spring.
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[cfg_attr(feature = "serde", serde(default))]
        pub struct Pose {
            $($(#[$doc])* pub $field: f64,)*
        }

        named! {
            /// One of the things that can move in a [`Pose`].
            pub enum Channel ("channel") {
                $($(#[$doc])* $variant = $text,)*
            }
        }

        impl Pose {
            /// Awake, still and looking straight ahead.
            pub const REST: Self = Self { $($field: $rest,)* };

            /// The speed of a body that does not move.
            pub(crate) const MOTIONLESS: Self = Self { $($field: 0.0,)* };
        }

        impl Index<Channel> for Pose {
            type Output = f64;

            fn index(&self, channel: Channel) -> &f64 {
                match channel {
                    $(Channel::$variant => &self.$field,)*
                }
            }
        }

        impl IndexMut<Channel> for Pose {
            fn index_mut(&mut self, channel: Channel) -> &mut f64 {
                match channel {
                    $(Channel::$variant => &mut self.$field,)*
                }
            }
        }
    };
}

channels! {
    /// Sideways shift.
    x X "x" 0.0;
    /// Jump height, negative upwards. Driven by gravity: use a gesture.
    y Y "y" 0.0;
    /// Vertical shift that gravity ignores, negative upwards.
    float Float "float" 0.0;
    /// Lean, in degrees.
    tilt Tilt "tilt" 0.0;
    /// Turns the body like a wheel. The face stays upright.
    roll Roll "roll" 0.0;
    /// Positive is short and wide, negative is tall and thin.
    squash Squash "squash" 0.0;
    /// Size of the body.
    puff Puff "puff" 1.0;
    /// How much the body sinks into its lower half, from 0 to 1.
    sag Sag "sag" 0.0;
    /// How much the shape softens into a circle, from 0 to 1.
    melt Melt "melt" 0.0;
    /// Height of the waves that run along the edge.
    ripple Ripple "ripple" 0.0;
    /// How far the top trails behind the bottom. Follows movement by itself.
    sway Sway "sway" 0.0;
    /// Turn to the sides. Positive looks right.
    yaw Yaw "yaw" 0.0;
    /// Nod. Positive looks up.
    pitch Pitch "pitch" 0.0;
    /// How open the eyes are, from 0 to 1.
    open Open "open" 1.0;
    /// -1 closes the left eye, 1 closes the right one.
    wink Wink "wink" 0.0;
    /// Width of the eyes.
    wide Wide "wide" 1.0;
    /// Slant of the eyelids: positive is angry, negative is sad.
    slant Slant "slant" 0.0;
    /// Bends the eyes: 1 is `^ ^`, -1 is asleep.
    arc Arc "arc" 0.0;
    /// Size of the eyes.
    grow Grow "grow" 1.0;
    /// Visibility of the glint in the eyes, from 0 to 1.
    glint Glint "glint" 1.0;
    /// Light inside the body, from 0 to 1.
    glow Glow "glow" 0.0;
}

impl Pose {
    /// The same pose, with what some other one has wherever it cannot be drawn.
    pub(crate) fn or(mut self, other: &Self) -> Self {
        for channel in Channel::ALL {
            if !is_sound(self[*channel]) {
                self[*channel] = other[*channel];
            }
        }

        self
    }
}

impl Default for Pose {
    fn default() -> Self {
        Self::REST
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_reach_every_channel_by_its_name() {
        let mut pose = Pose::REST;

        for (index, channel) in Channel::ALL.iter().enumerate() {
            pose[*channel] = index as f64;
        }

        assert_eq!((pose.x, pose.roll, pose.glow), (0.0, 4.0, 20.0));
        assert_eq!("glow".parse(), Ok(Channel::Glow));
    }
}
