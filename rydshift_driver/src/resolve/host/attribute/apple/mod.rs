//! `#[rydshift_tool::apple(..)]`: what each entry says of the item it is on. Names are Swift's:
//! a type by its module and its names in it, a member by its full name with its labels.

pub(super) mod binding;

use rustc_span::Span;
use rydshift_ir::host::swift::{
    ApplePlatform, Availability, Isolation, RawKind, Since, SwiftHostType, SwiftPath, is_identifier,
};

use super::{Entry, Place, Value};
use crate::resolve::Resolver;
use binding::{Adapting, AppleBinding, Spelled};

/// What `rydshift_tool::apple` says of the item it is on.
#[derive(Clone, Debug)]
pub(in crate::resolve) enum AppleItem {
    /// A struct whose values are Swift's: a framework's class or structure, or the runtime's.
    Type(SwiftHostType),
    /// A struct whose one field is the raw value of a type of Swift's.
    Raw { platform: SwiftPath, kind: RawKind },
    /// A fieldless enum whose variants are the cases of an enum of Swift's.
    Cases(SwiftPath),
    /// A variant of such an enum: its case.
    Case(String),
    /// A struct whose fields are the members of a structure of Swift's.
    Record(SwiftPath),
    /// A field of such a struct: its member.
    Member(String),
    /// A function that is an operation on the platform.
    Binding(AppleBinding),
    /// A function that makes an adapter of what it is handed.
    Adapting(Adapting),
    /// A trait that stands for a protocol of Swift's, which an impl conforms to through an
    /// adapter.
    Adapter(SwiftPath),
    /// A method of such a trait: the requirement the platform calls it for.
    Requirement(Spelled),
}

impl Resolver<'_> {
    /// What `entries` say of an item at `place`.
    pub(super) fn apple_item(
        &self,
        place: Place,
        entries: &[Entry],
        span: Span,
    ) -> Option<AppleItem> {
        match place {
            Place::Struct => self.apple_struct(entries, span),
            Place::Enum => {
                let entry = self.single(entries, span)?;
                match (entry.key.as_str(), &entry.value) {
                    ("cases", Value::Text(path)) => {
                        Some(AppleItem::Cases(self.swift_path(path, entry.span)?))
                    }
                    _ => self.unknown(entry, "an enum"),
                }
            }
            Place::Field => {
                let entry = self.single(entries, span)?;
                match (entry.key.as_str(), &entry.value) {
                    ("member", Value::Text(name)) => {
                        Some(AppleItem::Member(self.swift_name(name, entry.span)?))
                    }
                    _ => self.unknown(entry, "a field"),
                }
            }
            Place::Variant => {
                let entry = self.single(entries, span)?;
                match (entry.key.as_str(), &entry.value) {
                    ("case", Value::Text(name)) => {
                        Some(AppleItem::Case(self.swift_name(name, entry.span)?))
                    }
                    _ => self.unknown(entry, "a variant"),
                }
            }
            Place::Trait => {
                let entry = self.single(entries, span)?;
                match (entry.key.as_str(), &entry.value) {
                    ("adapter", Value::Text(path)) => {
                        Some(AppleItem::Adapter(self.swift_path(path, entry.span)?))
                    }
                    _ => self.unknown(entry, "a trait"),
                }
            }
            Place::Function => match entries {
                [entry] if entry.key.as_str() == "requirement" => match &entry.value {
                    Value::Text(text) => {
                        Some(AppleItem::Requirement(self.spelled(text, entry.span)?))
                    }
                    Value::Word => self.unknown(entry, "a function"),
                },
                _ => self.apple_binding(entries, span),
            },
        }
    }

    /// A struct's attribute: what its values are, and what is said of that.
    fn apple_struct(&self, entries: &[Entry], span: Span) -> Option<AppleItem> {
        let mut kind = None;
        let (mut main_actor, mut options, mut available) = (None, None, None);
        for entry in entries {
            let read = match (entry.key.as_str(), &entry.value) {
                ("main_actor", Value::Word) => {
                    main_actor = Some(entry);
                    continue;
                }
                ("available", Value::Text(text)) => {
                    available = Some((entry, self.availability(text, entry.span)?));
                    continue;
                }
                ("options", Value::Word) => {
                    options = Some(entry);
                    continue;
                }
                ("class", Value::Text(path)) => {
                    StructKind::Class(self.swift_path(path, entry.span)?)
                }
                ("protocol", Value::Text(path)) => {
                    StructKind::Protocol(self.swift_path(path, entry.span)?)
                }
                ("structure", Value::Text(path)) => {
                    StructKind::Structure(self.swift_path(path, entry.span)?)
                }
                ("raw", Value::Text(path)) => StructKind::Raw(self.swift_path(path, entry.span)?),
                ("record", Value::Text(path)) => {
                    StructKind::Record(self.swift_path(path, entry.span)?)
                }
                ("error", Value::Word) => StructKind::Error,
                ("platform", Value::Word) => StructKind::Platform,
                ("main_thread", Value::Word) => StructKind::MainThread,
                ("token", Value::Word) => StructKind::Token,
                _ => return self.unknown(entry, "a struct"),
            };
            if kind.replace(read).is_some() {
                self.error(
                    entry.span,
                    "rydshift: an Apple type is one kind of type, said once",
                );
                return None;
            }
        }
        let Some(kind) = kind else {
            self.error(span, "rydshift: an Apple type says what kind of type it is");
            return None;
        };
        let isolation = match (&kind, main_actor) {
            (_, None) => Isolation::Nonisolated,
            (StructKind::Class(_) | StructKind::Protocol(_), Some(_)) => Isolation::MainActor,
            (_, Some(entry)) => return self.misplaced(entry),
        };
        let kind_of_raw = match (&kind, options) {
            (_, None) => RawKind::Enumeration,
            (StructKind::Raw(_), Some(_)) => RawKind::Options,
            (_, Some(entry)) => return self.misplaced(entry),
        };
        let availability = match (&kind, available) {
            (StructKind::Token, None) => {
                self.error(
                    span,
                    "rydshift: a token says what it proves: `available = \"..\"`",
                );
                return None;
            }
            (StructKind::Token, Some((_, availability))) => availability,
            (StructKind::Class(_) | StructKind::Protocol(_) | StructKind::Structure(_), None) => {
                Availability::ALWAYS
            }
            (
                StructKind::Class(_) | StructKind::Protocol(_) | StructKind::Structure(_),
                Some((entry, availability)),
            ) => self.presence(availability, entry.span)?,
            (
                StructKind::Raw(_)
                | StructKind::Record(_)
                | StructKind::Error
                | StructKind::Platform
                | StructKind::MainThread,
                None,
            ) => Availability::ALWAYS,
            (
                StructKind::Raw(_)
                | StructKind::Record(_)
                | StructKind::Error
                | StructKind::Platform
                | StructKind::MainThread,
                Some((entry, _)),
            ) => return self.misplaced(entry),
        };
        Some(match kind {
            StructKind::Class(path) => AppleItem::Type(SwiftHostType::Class {
                path,
                isolation,
                availability,
            }),
            StructKind::Protocol(path) => AppleItem::Type(SwiftHostType::Existential {
                path,
                isolation,
                availability,
            }),
            StructKind::Structure(path) => {
                AppleItem::Type(SwiftHostType::Structure { path, availability })
            }
            StructKind::Token => AppleItem::Type(SwiftHostType::Available(availability)),
            StructKind::Raw(platform) => AppleItem::Raw {
                platform,
                kind: kind_of_raw,
            },
            StructKind::Record(path) => AppleItem::Record(path),
            StructKind::Error => AppleItem::Type(SwiftHostType::Error),
            StructKind::Platform => AppleItem::Type(SwiftHostType::Platform),
            StructKind::MainThread => AppleItem::Type(SwiftHostType::MainThread),
        })
    }

    /// `macOS 26.0, iOS 26.0, macCatalyst 26.0`: since when each platform named has it, and that
    /// each not named does not.
    fn availability(&self, text: &str, span: Span) -> Option<Availability> {
        let availability = Availability::parse(text);
        if availability.is_none() {
            self.error(
                span,
                format!("rydshift: `{text}` is not where something is: `macOS 26.0, iOS 26.0, macCatalyst 26.0`, each platform once"),
            );
        }
        availability
    }

    /// Where a type is: a type is bound only where the oldest version the runtime supports has
    /// it, so that naming it is never newer than the program.
    fn presence(&self, availability: Availability, span: Span) -> Option<Availability> {
        let since = |platform: ApplePlatform| match availability.on(platform) {
            Since::Version(version) if version > platform.baseline() => None,
            Since::Version(_) | Since::Always => Some(Since::Always),
            Since::Never => Some(Since::Never),
        };
        let present = (|| {
            Some(Availability {
                macos: since(ApplePlatform::Macos)?,
                ios: since(ApplePlatform::Ios)?,
                catalyst: since(ApplePlatform::Catalyst)?,
            })
        })();
        if present.is_none() {
            self.error(
                span,
                "rydshift: a type is bound only where the oldest version the runtime supports has it",
            );
        }
        present
    }

    /// `Module.Name`, the path of a type of Swift's.
    fn swift_path(&self, text: &str, span: Span) -> Option<SwiftPath> {
        let path = SwiftPath::parse(text);
        if path.is_none() {
            self.error(
                span,
                format!("rydshift: `{text}` is not a Swift type: `Module.Name`"),
            );
        }
        path
    }

    /// A member's name, which is an identifier.
    fn swift_name(&self, text: &str, span: Span) -> Option<String> {
        if is_identifier(text) {
            return Some(text.to_owned());
        }
        self.error(span, format!("rydshift: `{text}` is not a Swift name"));
        None
    }

    fn misplaced<T>(&self, entry: &Entry) -> Option<T> {
        self.error(
            entry.span,
            format!(
                "rydshift: `{}` is not said of this kind of Apple type",
                entry.key.as_str()
            ),
        );
        None
    }
}

/// What kind of type a struct's attribute says it is.
enum StructKind {
    Class(SwiftPath),
    Protocol(SwiftPath),
    Structure(SwiftPath),
    Raw(SwiftPath),
    Record(SwiftPath),
    Error,
    Platform,
    MainThread,
    Token,
}
