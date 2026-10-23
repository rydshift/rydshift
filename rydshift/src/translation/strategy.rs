//! The strategies of each decision, as a scope writes them.

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// What a decision is set to.
pub trait Strategy: Sized + Clone {
    /// The strategy `text` names.
    fn parse(text: &str) -> Option<Self>;
    /// The strategy as a scope writes it.
    fn as_text(&self) -> String;
    /// What `parse` takes, for a message: the names of the strategies, or what a value is.
    fn named() -> Vec<&'static str>;
    /// Whether it is the program's, which every crate of it shares, so that it is set in
    /// `[translation]` alone: it decides how values are held, or how the output's files are
    /// linked, and a value made in one scope is read in another.
    fn build_only(&self) -> bool;
}

/// A decision's strategies, each a name; `build only` marks those that are the program's.
macro_rules! strategies {
    (
        $(#[$meta:meta])* $name:ident {
            $($(#[$variant_meta:meta])* $variant:ident => $text:literal $(, build only $build:tt)?;)+
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $name {
            $($(#[$variant_meta])* $variant,)+
        }

        /// A strategy is kept as a scope writes it, in the registry and wherever else.
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let text = String::deserialize(deserializer)?;
                <Self as Strategy>::parse(&text).ok_or_else(|| {
                    de::Error::custom(format!(
                        "`{text}` is no strategy: they are {}",
                        super::listed(&Self::named())
                    ))
                })
            }
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant,)+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $text,)+
                }
            }
        }

        impl Strategy for $name {
            fn parse(text: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|strategy| strategy.as_str() == text)
            }

            fn as_text(&self) -> String {
                self.as_str().to_owned()
            }

            fn named() -> Vec<&'static str> {
                Self::ALL.iter().map(|strategy| strategy.as_str()).collect()
            }

            fn build_only(&self) -> bool {
                match self {
                    $($name::$variant => strategies!(@build $($build)?),)+
                }
            }
        }
    };
    (@build) => { false };
    (@build $build:tt) => { true };
}

strategies! {
    /// What an integer operation that overflows does, or how integers are held.
    Integers {
        /// It wraps around, as a release build's does.
        Wrapping => "wrapping";
        /// It panics, as a debug build's does.
        Checked => "checked";
        /// `isize` and `usize` are bigints, as the wider integers are, so every integer is
        /// exact; an overflow does what the crate's profile says.
        Bigint => "bigint", build only !;
        /// Every integer is a number and its operators are JavaScript's own: nothing wraps or
        /// checks, a value past 2^53 is rounded, and `/` by zero is no panic. For code that
        /// overflows nowhere; a narrower scope can set `wrapping` or `checked` back.
        NumberUnchecked => "number-unchecked", build only !;
    }
}

strategies! {
    /// Whether indexing, `unwrap` and `expect` check what they reach. Rust's do, and panic
    /// where it is not there; under `unchecked` the author promises it always is, as
    /// `get_unchecked` and `unwrap_unchecked` take the author's word, and nothing is checked.
    Bounds {
        Checked => "checked";
        Unchecked => "unchecked";
    }
}

strategies! {
    /// How an `f32` is computed: rounded to an `f32` after each operation and cast, as Rust
    /// computes it, or not rounded, so that it holds the `f64` a JavaScript number computes.
    Single {
        Exact => "exact";
        Double => "f64";
    }
}

strategies! {
    /// What `==` and `!=` compare: values, through the type's `PartialEq` as Rust does, or the
    /// identity of objects, as JavaScript's `===` does.
    Equality {
        Structural => "structural";
        Reference => "reference";
    }
}

strategies! {
    /// How the values of an enum whose variants hold nothing are written: as a union of string
    /// literals alone, or with a frozen object of them beside the type for JavaScript to name
    /// them by.
    Fieldless {
        Union => "union";
        Object => "object";
    }
}

strategies! {
    /// How `format_args!` is written: by the runtime, which implements Rust's format
    /// specification, or as one template literal where every placeholder is a plain `{}` of
    /// `Display`, made where the arguments are.
    Formatting {
        Exact => "exact";
        Template => "template";
    }
}

strategies! {
    /// What text is measured in: UTF-8 bytes, as Rust measures it, or the UTF-16 code units a
    /// JavaScript string is made of. The runtime is the program's, so it measures alike for
    /// every crate.
    Strings {
        Utf8 => "utf8", build only !;
        Utf16 => "utf16", build only !;
    }
}

strategies! {
    /// How a Rust name is written in the output: in JavaScript's cases, `snake_case` values
    /// in `camelCase`, or as Rust writes it.
    Names {
        Camel => "camel", build only !;
        Preserve => "preserve", build only !;
    }
}

strategies! {
    /// How a module of the output names a module it imports: by its `.ts` file, by the `.js`
    /// file it is compiled to, or by its path alone, which a bundler resolves.
    Imports {
        Ts => "ts", build only !;
        Js => "js", build only !;
        None => "none", build only !;
    }
}

strategies! {
    /// What a panic does. The program's runtime does it for every crate, so a crate cannot
    /// decide it for itself; a build decides it as Rust does, by the profile's `panic`.
    Panics {
        /// It unwinds as a thrown `RustPanic`, running the destructors of every scope it
        /// leaves, as `panic = "unwind"` does.
        Throw => "throw", build only !;
        /// It is reported and ends the process where it is, as `panic = "abort"` does.
        Abort => "abort", build only !;
        /// It ends the process where it is, reported by nothing, as `panic = "immediate-abort"`
        /// does.
        ImmediateAbort => "immediate-abort", build only !;
    }
}

/// Rust unwinds on a panic unless a profile says otherwise.
impl Default for Panics {
    fn default() -> Panics {
        Panics::Throw
    }
}

/// The key a value of an enum carries the name of its variant under, in place of `tag`.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Tag(pub String);

impl Strategy for Tag {
    fn parse(text: &str) -> Option<Self> {
        let mut characters = text.chars();
        let leads = characters
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic() || first == '_' || first == '$');
        (leads
            && characters.all(|character| {
                character.is_ascii_alphanumeric() || character == '_' || character == '$'
            }))
        .then(|| Tag(text.to_owned()))
    }

    fn as_text(&self) -> String {
        self.0.clone()
    }

    fn named() -> Vec<&'static str> {
        vec!["a JavaScript identifier"]
    }

    fn build_only(&self) -> bool {
        false
    }
}

/// The specifier generated code imports the runtime by, in place of `@rydshift/mirror`.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Specifier(pub String);

impl Strategy for Specifier {
    fn parse(text: &str) -> Option<Self> {
        (!text.trim().is_empty() && text.trim() == text).then(|| Specifier(text.to_owned()))
    }

    fn as_text(&self) -> String {
        self.0.clone()
    }

    fn named() -> Vec<&'static str> {
        vec!["a module specifier"]
    }

    fn build_only(&self) -> bool {
        true
    }
}
