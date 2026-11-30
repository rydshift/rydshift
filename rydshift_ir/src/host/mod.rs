//! What the platforms provide: the items a crate declares with a platform's attribute
//! (`#[rydshift_tool::web(..)]`), which are never translated. A binding's type is the platform's
//! own, and a call of one is the platform's operation. Each platform's bindings are its own
//! module; a back end reaches the platforms its `Capabilities` lists.

pub mod swift;
pub mod web;

use super::symbol::SymbolId;
use super::types::Type;

/// A platform whose bindings a back end may reach.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug,
)]
pub enum HostPlatform {
    /// The web's: `rydshift_tool::web`.
    Web,
    /// Apple's, which Swift calls: `rydshift_tool::apple`.
    Apple,
}

impl HostPlatform {
    /// Every platform, as the `rydshift_platform` cfg declares its values.
    pub const ALL: [HostPlatform; 2] = [HostPlatform::Web, HostPlatform::Apple];

    /// The value of the `rydshift_platform` cfg a crate compiled for a back end that reaches the
    /// platform is given: `#[cfg(rydshift_platform = "apple")]`.
    pub const fn cfg_value(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Apple => "apple",
        }
    }

    /// The platform whose cfg value `value` is.
    pub fn of_cfg_value(value: &str) -> Option<HostPlatform> {
        Self::ALL
            .into_iter()
            .find(|platform| platform.cfg_value() == value)
    }

    /// What a diagnostic calls the platform.
    pub const fn described(self) -> &'static str {
        match self {
            Self::Web => "the web",
            Self::Apple => "Apple's platforms",
        }
    }
}

/// A call of a binding, as its platform calls it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum HostCall {
    Web(web::WebCall),
    Swift(swift::SwiftCall),
}

impl HostCall {
    pub const fn platform(&self) -> HostPlatform {
        match self {
            Self::Web(_) => HostPlatform::Web,
            Self::Swift(_) => HostPlatform::Apple,
        }
    }
}

/// A protocol of a platform's that a trait of the crate stands for, which an impl of the trait
/// conforms to.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum HostProtocol {
    Swift(swift::conformance::SwiftConformance),
}

/// A type a platform provides: a struct a crate declares with the platform's attribute, whose
/// values are the platform's own. Nothing of the crate drops one.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum HostType {
    Web(web::WebType),
    Swift(swift::SwiftHostType),
}

impl HostType {
    pub const fn platform(&self) -> HostPlatform {
        match self {
            Self::Web(_) => HostPlatform::Web,
            Self::Swift(_) => HostPlatform::Apple,
        }
    }

    /// The Rust types the platform's type is over.
    pub fn arguments(&self) -> &[Type] {
        match self {
            Self::Web(web::WebType::Runtime { arguments, .. })
            | Self::Swift(swift::SwiftHostType::Structure { arguments, .. }) => arguments,
            Self::Swift(swift::SwiftHostType::Pending { output }) => std::slice::from_ref(output),
            Self::Web(
                web::WebType::Interface(_) | web::WebType::Value | web::WebType::Function,
            )
            | Self::Swift(_) => &[],
        }
    }

    /// The same platform type over what `map` makes of each of its arguments.
    pub fn map_arguments(&self, mut map: impl FnMut(&Type) -> Type) -> Self {
        match self {
            Self::Swift(swift::SwiftHostType::Pending { output }) => {
                Self::Swift(swift::SwiftHostType::Pending {
                    output: map(output),
                })
            }
            Self::Web(web::WebType::Runtime { class, arguments }) => {
                Self::Web(web::WebType::Runtime {
                    class: *class,
                    arguments: arguments.iter().map(&mut map).collect(),
                })
            }
            Self::Swift(swift::SwiftHostType::Structure {
                path,
                availability,
                arguments,
                conforming,
            }) => Self::Swift(swift::SwiftHostType::Structure {
                path: path.clone(),
                availability: *availability,
                arguments: arguments.iter().map(&mut map).collect(),
                conforming: conforming.clone(),
            }),
            Self::Web(
                web::WebType::Interface(_) | web::WebType::Value | web::WebType::Function,
            )
            | Self::Swift(_) => self.clone(),
        }
    }
}

/// How a closure the platform calls may be called, by its `Fn` trait.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CallbackKind {
    /// `Fn`: again while it runs, as often as the platform likes.
    Shared,
    /// `FnMut`: once at a time.
    Exclusive,
    /// `FnOnce`: once.
    Once,
}

impl CallbackKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Shared => "shared",
            Self::Exclusive => "exclusive",
            Self::Once => "once",
        }
    }
}

/// A feature's token, which the platform giving what it proves makes: a struct of the crate
/// whose fields are all `()`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug)]
pub struct TokenShape {
    pub adt: SymbolId,
    pub fields: usize,
}
