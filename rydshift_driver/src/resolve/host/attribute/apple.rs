//! `#[rydshift_tool::apple(..)]`: what each entry says of the item it is on. Names are Swift's:
//! a type by its module and its names in it, a member by its full name with its labels.

use rustc_span::Span;
use rydshift_ir::host::swift::{
    Access, Detection, Isolation, RawKind, SwiftHostType, SwiftPath, is_identifier,
};

use super::{Entry, Place, Value};
use crate::resolve::Resolver;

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
}

/// A function that is an operation on the platform.
#[derive(Clone, Debug)]
pub(in crate::resolve) struct AppleBinding {
    pub operation: AppleOperation,
    /// It returns `Result<T, Error>`, `Error` what it throws.
    pub throws: bool,
    /// Where it runs, where the attribute says so; otherwise where the type it is of runs.
    pub isolation: Option<Isolation>,
}

/// A name as Swift writes it with its labels, `components(separatedBy:)`: each `None` a `_`.
#[derive(Clone, Debug)]
pub(in crate::resolve) struct Spelled {
    pub name: String,
    pub labels: Vec<Option<String>>,
}

/// An operation as the attribute names it. What it is on, where it is a type, is the type the
/// binding's impl is of.
#[derive(Clone, Debug)]
pub(in crate::resolve) enum AppleOperation {
    Initializer(Vec<Option<String>>),
    Method(Spelled),
    StaticMethod(Spelled),
    Function {
        module: String,
        spelled: Spelled,
    },
    Property {
        name: String,
        access: Access,
    },
    StaticProperty {
        name: String,
        access: Access,
    },
    Subscript {
        labels: Vec<Option<String>>,
        access: Access,
    },
    Upcast,
    Downcast,
    Identical,
    Identity,
    Detect(Detection),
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
                self.unknown(entry, "a trait")
            }
            Place::Function => self.apple_binding(entries, span),
        }
    }

    /// A struct's attribute: what its values are, and what is said of that.
    fn apple_struct(&self, entries: &[Entry], span: Span) -> Option<AppleItem> {
        let mut kind = None;
        let (mut main_actor, mut options) = (None, None);
        for entry in entries {
            let read = match (entry.key.as_str(), &entry.value) {
                ("main_actor", Value::Word) => {
                    main_actor = Some(entry);
                    continue;
                }
                ("options", Value::Word) => {
                    options = Some(entry);
                    continue;
                }
                ("class", Value::Text(path)) => {
                    StructKind::Class(self.swift_path(path, entry.span)?)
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
            (StructKind::Class(_), Some(_)) => Isolation::MainActor,
            (_, Some(entry)) => return self.misplaced(entry),
        };
        let kind_of_raw = match (&kind, options) {
            (_, None) => RawKind::Enumeration,
            (StructKind::Raw(_), Some(_)) => RawKind::Options,
            (_, Some(entry)) => return self.misplaced(entry),
        };
        Some(match kind {
            StructKind::Class(path) => AppleItem::Type(SwiftHostType::Class { path, isolation }),
            StructKind::Structure(path) => AppleItem::Type(SwiftHostType::Structure(path)),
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

    fn apple_binding(&self, entries: &[Entry], span: Span) -> Option<AppleItem> {
        let mut operation = None;
        let mut throws = false;
        let mut access = Access::Get;
        let mut isolation = None;
        for entry in entries {
            let read = match (entry.key.as_str(), &entry.value) {
                ("throws", Value::Word) => {
                    throws = true;
                    continue;
                }
                ("set", Value::Word) => {
                    access = Access::Set;
                    continue;
                }
                ("main_actor" | "nonisolated", Value::Word) => {
                    let said = match entry.key.as_str() {
                        "main_actor" => Isolation::MainActor,
                        _ => Isolation::Nonisolated,
                    };
                    if isolation.replace(said).is_some() {
                        self.error(
                            entry.span,
                            "rydshift: a binding runs on the main actor or is nonisolated, and says so once",
                        );
                        return None;
                    }
                    continue;
                }
                ("init", Value::Text(text)) => {
                    let spelled = self.spelled(text, entry.span)?;
                    if spelled.name != "init" {
                        self.error(entry.span, "rydshift: an initializer is spelled `init(..)`");
                        return None;
                    }
                    AppleOperation::Initializer(spelled.labels)
                }
                ("method", Value::Text(text)) => {
                    AppleOperation::Method(self.spelled(text, entry.span)?)
                }
                ("static_method", Value::Text(text)) => {
                    AppleOperation::StaticMethod(self.spelled(text, entry.span)?)
                }
                ("function", Value::Text(text)) => {
                    let Some((module, rest)) = text.split_once('.') else {
                        self.error(
                            entry.span,
                            format!("rydshift: `{text}` is not a function of a module: `Module.name(..)`"),
                        );
                        return None;
                    };
                    if !is_identifier(module) {
                        self.error(
                            entry.span,
                            format!("rydshift: `{text}` is not a function of a module: `Module.name(..)`"),
                        );
                        return None;
                    }
                    AppleOperation::Function {
                        module: module.to_owned(),
                        spelled: self.spelled(rest, entry.span)?,
                    }
                }
                ("property", Value::Text(name)) => AppleOperation::Property {
                    name: self.swift_name(name, entry.span)?,
                    access: Access::Get,
                },
                ("static_property", Value::Text(name)) => AppleOperation::StaticProperty {
                    name: self.swift_name(name, entry.span)?,
                    access: Access::Get,
                },
                ("subscript", Value::Text(text)) => {
                    let spelled = self.spelled(text, entry.span)?;
                    if spelled.name != "subscript" {
                        self.error(
                            entry.span,
                            "rydshift: a subscript is spelled `subscript(..)`",
                        );
                        return None;
                    }
                    AppleOperation::Subscript {
                        labels: spelled.labels,
                        access: Access::Get,
                    }
                }
                ("upcast", Value::Word) => AppleOperation::Upcast,
                ("downcast", Value::Word) => AppleOperation::Downcast,
                ("identical", Value::Word) => AppleOperation::Identical,
                ("identity", Value::Word) => AppleOperation::Identity,
                ("detect_platform", Value::Word) => AppleOperation::Detect(Detection::Platform),
                ("detect_main_thread", Value::Word) => {
                    AppleOperation::Detect(Detection::MainThread)
                }
                _ => return self.unknown(entry, "a function"),
            };
            if operation.replace(read).is_some() {
                self.error(entry.span, "rydshift: a host binding has one operation");
                return None;
            }
        }
        let Some(operation) = operation else {
            self.error(span, "rydshift: a host binding names its operation");
            return None;
        };
        let operation = match (operation, access) {
            (operation, Access::Get) => operation,
            (AppleOperation::Property { name, .. }, Access::Set) => AppleOperation::Property {
                name,
                access: Access::Set,
            },
            (AppleOperation::StaticProperty { name, .. }, Access::Set) => {
                AppleOperation::StaticProperty {
                    name,
                    access: Access::Set,
                }
            }
            (AppleOperation::Subscript { labels, .. }, Access::Set) => AppleOperation::Subscript {
                labels,
                access: Access::Set,
            },
            (
                AppleOperation::Initializer(_)
                | AppleOperation::Method(_)
                | AppleOperation::StaticMethod(_)
                | AppleOperation::Function { .. }
                | AppleOperation::Upcast
                | AppleOperation::Downcast
                | AppleOperation::Identical
                | AppleOperation::Identity
                | AppleOperation::Detect(_),
                Access::Set,
            ) => {
                self.error(span, "rydshift: `set` is said of a property or a subscript");
                return None;
            }
        };
        Some(AppleItem::Binding(AppleBinding {
            operation,
            throws,
            isolation,
        }))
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

    /// `name(label:_:)`: a name and the label of each argument.
    fn spelled(&self, text: &str, span: Span) -> Option<Spelled> {
        let parsed = text
            .strip_suffix(')')
            .and_then(|rest| rest.split_once('('))
            .and_then(|(name, labels)| {
                if !is_identifier(name) {
                    return None;
                }
                let labels = match labels {
                    "" => Vec::new(),
                    labels => labels
                        .strip_suffix(':')?
                        .split(':')
                        .map(|label| match label {
                            "_" => Some(None),
                            label if is_identifier(label) => Some(Some(label.to_owned())),
                            _ => None,
                        })
                        .collect::<Option<Vec<_>>>()?,
                };
                Some(Spelled {
                    name: name.to_owned(),
                    labels,
                })
            });
        if parsed.is_none() {
            self.error(
                span,
                format!("rydshift: `{text}` is not a Swift name with its labels: `name(label:_:)`"),
            );
        }
        parsed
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
    Structure(SwiftPath),
    Raw(SwiftPath),
    Record(SwiftPath),
    Error,
    Platform,
    MainThread,
}
