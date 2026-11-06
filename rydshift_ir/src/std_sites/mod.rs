//! Panic sites inside the standard library, divided by the runtime family that uses them.

/// A family's enum of sites, and `ALL`, every site of it in order, which the driver locates and
/// the runtime's table of the family holds in the same order.
macro_rules! sites {
    ($(#[$attribute:meta])* pub enum $name:ident { $($(#[$variant_attribute:meta])* $variant:ident,)* }) => {
        $(#[$attribute])*
        #[derive(
            serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord,
            Debug,
        )]
        pub enum $name {
            $($(#[$variant_attribute])* $variant,)*
        }

        impl $name {
            /// Every site, in the order the runtime's table holds them.
            pub const ALL: &'static [$name] = &[$($name::$variant,)*];
        }
    };
}

mod collections;
mod iterators;
mod library;
mod slices;
mod text;

pub use collections::CollectionsSite;
pub use iterators::IteratorsSite;
pub use library::LibrarySite;
pub use slices::SlicesSite;
pub use text::TextSite;

/// The family of the runtime's table of standard-library locations a site belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SiteFamily {
    Collections,
    Slices,
    Iterators,
    Text,
    Library,
}

impl SiteFamily {
    /// Every family, in the order the runtime's table holds them.
    pub const ALL: &'static [SiteFamily] = &[
        Self::Collections,
        Self::Slices,
        Self::Iterators,
        Self::Text,
        Self::Library,
    ];

    /// The family's field of the runtime's table.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Collections => "collections",
            Self::Slices => "slices",
            Self::Iterators => "iterators",
            Self::Text => "text",
            Self::Library => "library",
        }
    }
}

impl crate::symbol::StdPanicSite {
    /// The family of the runtime's table that holds the site, and its field there: the
    /// variant's name in lower camel case.
    pub fn member(self) -> (SiteFamily, String) {
        let (family, name) = match self {
            Self::Collections(site) => (SiteFamily::Collections, format!("{site:?}")),
            Self::Slices(site) => (SiteFamily::Slices, format!("{site:?}")),
            Self::Iterators(site) => (SiteFamily::Iterators, format!("{site:?}")),
            Self::Text(site) => (SiteFamily::Text, format!("{site:?}")),
            Self::Library(site) => (SiteFamily::Library, format!("{site:?}")),
        };
        let mut letters = name.chars();
        let field = letters.next().map_or_else(String::new, |first| {
            first.to_lowercase().chain(letters).collect()
        });
        (family, field)
    }
}
