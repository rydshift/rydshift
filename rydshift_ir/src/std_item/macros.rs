//! The macros the standard library's tables are written with.

/// An enum of standard items, each parsed from the names Rust gives it.
macro_rules! parsed_items {
    ($(#[$attribute:meta])* $visibility:vis enum $name:ident { $($(#[$variant_attribute:meta])* $variant:ident = $rust:literal $(| $alias:literal)*,)* }) => {
        $(#[$attribute])*
        #[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
        $visibility enum $name {
            $($(#[$variant_attribute])* $variant,)*
        }

        impl $name {
            pub fn parse(name: &str) -> Option<Self> {
                Some(match name {
                    $($rust $(| $alias)* => Self::$variant,)*
                    _ => return None,
                })
            }
        }
    };
}

/// An enum of methods that keeps the name Rust gives each: parsed into a variant once and
/// printed from it, with no string compared in between.
macro_rules! named_methods {
    ($(#[$attribute:meta])* $visibility:vis enum $name:ident { $($(#[$variant_attribute:meta])* $variant:ident = $rust:literal,)* }) => {
        parsed_items! {
            $(#[$attribute])*
            $visibility enum $name {
                $($(#[$variant_attribute])* $variant = $rust,)*
            }
        }

        impl $name {
            /// The method's name in Rust.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $rust,)*
                }
            }
        }
    };
}
