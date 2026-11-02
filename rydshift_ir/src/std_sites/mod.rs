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
