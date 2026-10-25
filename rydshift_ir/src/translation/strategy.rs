//! The strategies of each decision, as a scope writes them.

use serde::{Deserialize, Serialize};

/// What a decision is set to, one of a closed set of strategies.
pub trait Strategy: Sized + Copy {
    /// The strategy `text` names.
    fn parse(text: &str) -> Option<Self>;
    /// The strategy as a scope writes it.
    fn as_text(self) -> &'static str;
    /// The names of the strategies.
    fn named() -> Vec<&'static str>;
}

/// A decision's strategies, each a name: an enum, and what reads it from the text a scope
/// writes. The driver's decisions and a back end's are written with it alike.
#[macro_export]
macro_rules! strategies {
    (
        $(#[$meta:meta])* $visibility:vis $name:ident {
            $($(#[$variant_meta:meta])* $variant:ident => $text:literal;)+
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        $visibility enum $name {
            $($(#[$variant_meta])* $variant,)+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant,)+];
        }

        impl $crate::translation::Strategy for $name {
            fn parse(text: &str) -> Option<Self> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|strategy| <$name as $crate::translation::Strategy>::as_text(*strategy) == text)
            }

            fn as_text(self) -> &'static str {
                match self {
                    $($name::$variant => $text,)+
                }
            }

            fn named() -> Vec<&'static str> {
                Self::ALL
                    .iter()
                    .map(|strategy| <$name as $crate::translation::Strategy>::as_text(*strategy))
                    .collect()
            }
        }
    };
}

strategies! {
    /// What an integer operation that overflows does.
    pub Integers {
        /// It wraps around, as a release build's does.
        Wrapping => "wrapping";
        /// It panics, as a debug build's does.
        Checked => "checked";
        /// The author promises it never does, nor divides by zero, and nothing checks: the back
        /// end writes the operation its language has.
        Unchecked => "unchecked";
    }
}

strategies! {
    /// Whether indexing, `unwrap` and `expect` check what they reach. Rust's do, and panic
    /// where it is not there; under `unchecked` the author promises it always is, as
    /// `get_unchecked` and `unwrap_unchecked` take the author's word, and nothing is checked.
    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "kebab-case")]
    pub Bounds {
        Checked => "checked";
        Unchecked => "unchecked";
    }
}

strategies! {
    /// What a panic does. The program's runtime does it for every crate, so a crate cannot
    /// decide it for itself; a build decides it as Rust does, by the profile's `panic`.
    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "kebab-case")]
    pub Panics {
        /// It unwinds, running the destructors of every scope it leaves, as
        /// `panic = "unwind"` does.
        Throw => "throw";
        /// It is reported and ends the process where it is, as `panic = "abort"` does.
        Abort => "abort";
        /// It ends the process where it is, reported by nothing, as `panic = "immediate-abort"`
        /// does.
        ImmediateAbort => "immediate-abort";
    }
}

/// Rust unwinds on a panic unless a profile says otherwise.
impl Default for Panics {
    fn default() -> Panics {
        Panics::Throw
    }
}
