//! A function's `rydshift_tool::apple(..)`: the operation it is on the platform, named as Swift
//! names it with its labels, and what is said of where and since when it runs.

use rustc_span::Span;
use rydshift_ir::host::swift::availability::Availability;
use rydshift_ir::host::swift::{Access, Completion, Delivery, Detection, Isolation, is_identifier};

use super::AppleItem;
use crate::resolve::Resolver;
use crate::resolve::host::attribute::{Entry, Value};

/// A function that is an operation on the platform.
#[derive(Clone, Debug)]
pub(in crate::resolve) struct AppleBinding {
    pub operation: AppleOperation,
    /// It returns `Result<T, Error>`, `Error` what it throws.
    pub throws: bool,
    /// Where it runs, where the attribute says so; otherwise where the type it is of runs.
    pub isolation: Option<Isolation>,
    /// Since when each platform has it.
    pub availability: Availability,
    /// The module that declares it, where its type's does not.
    pub module: Option<String>,
    /// When the platform calls the closure it is handed, where it takes one.
    pub delivery: Option<Delivery>,
    /// The labels of the arguments a result builder takes, each handed as a closure of it.
    pub builders: Vec<String>,
    /// The labels of the arguments whose floats are CoreGraphics' `CGFloat` inside an optional
    /// or an array, where Swift converts none of them itself.
    pub measured: Vec<String>,
    /// Whether Swift awaits it, which the binding gives a `Pending` of.
    pub completion: Completion,
}

/// A name as Swift writes it with its labels, `components(separatedBy:)`: each `None` a `_`.
#[derive(Clone, Debug)]
pub(in crate::resolve) struct Spelled {
    pub name: String,
    pub labels: Vec<Option<String>>,
}

/// A name as Swift writes it: with its labels where it is a method's, alone where a property's.
pub(in crate::resolve) struct Named {
    pub name: String,
    pub labels: Option<Vec<Option<String>>>,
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
    /// Whether the platform has what the token the binding gives proves.
    DetectAvailable,
}

/// A function that makes an adapter of the value it is handed, of the type its type parameter
/// is: an object that conforms to the protocol the parameter's bound stands for.
#[derive(Clone, Debug)]
pub(in crate::resolve) struct Adapting {
    pub availability: Availability,
    pub module: Option<String>,
}

impl Resolver<'_> {
    pub(super) fn apple_binding(&self, entries: &[Entry], span: Span) -> Option<AppleItem> {
        let mut operation = None;
        let mut throws = false;
        let mut access = Access::Get;
        let mut isolation = None;
        let mut availability = Availability::ALWAYS;
        let mut module = None;
        let mut delivery = None;
        let mut adapt = None;
        let mut builders = Vec::new();
        let mut measured = Vec::new();
        let mut completion = Completion::Returned;
        for entry in entries {
            let read = match (entry.key.as_str(), &entry.value) {
                ("throws", Value::Word) => {
                    throws = true;
                    continue;
                }
                ("async", Value::Word) => {
                    completion = Completion::Awaited;
                    continue;
                }
                ("available", Value::Text(text)) => {
                    availability = self.availability(text, entry.span)?;
                    continue;
                }
                ("set", Value::Word) => {
                    access = Access::Set;
                    continue;
                }
                ("callback", Value::Text(text)) => {
                    let Some(said) = Delivery::parse(text) else {
                        self.error(
                            entry.span,
                            format!("rydshift: `{text}` is not when the platform calls a closure: `during`, `main` or `hopped`"),
                        );
                        return None;
                    };
                    delivery = Some(said);
                    continue;
                }
                ("module", Value::Text(name)) => {
                    if !is_identifier(name) {
                        self.error(
                            entry.span,
                            format!("rydshift: `{name}` is not a Swift module"),
                        );
                        return None;
                    }
                    module = Some(name.clone());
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
                ("detect_available", Value::Word) => AppleOperation::DetectAvailable,
                ("adapt", Value::Word) => {
                    adapt = Some(entry);
                    continue;
                }
                ("builder", Value::Text(label)) => {
                    builders.push(self.swift_name(label, entry.span)?);
                    continue;
                }
                ("measured", Value::Text(label)) => {
                    measured.push(self.swift_name(label, entry.span)?);
                    continue;
                }
                _ => return self.unknown(entry, "a function"),
            };
            if operation.replace(read).is_some() {
                self.error(entry.span, "rydshift: a host binding has one operation");
                return None;
            }
        }
        // An adapter's binding is said to be one, and what it makes is the platform's alone.
        if let Some(entry) = adapt {
            if operation.is_some()
                || throws
                || access == Access::Set
                || isolation.is_some()
                || delivery.is_some()
            {
                self.error(
                    entry.span,
                    "rydshift: an adapter's binding says only `adapt`, and where and since when it is",
                );
                return None;
            }
            return Some(AppleItem::Adapting(Adapting {
                availability,
                module,
            }));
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
                | AppleOperation::Detect(_)
                | AppleOperation::DetectAvailable,
                Access::Set,
            ) => {
                self.error(span, "rydshift: `set` is said of a property or a subscript");
                return None;
            }
        };
        // Swift awaits a call or a read, and nothing that is the value itself.
        let awaitable = match &operation {
            AppleOperation::Initializer(_)
            | AppleOperation::Method(_)
            | AppleOperation::StaticMethod(_)
            | AppleOperation::Function { .. } => true,
            AppleOperation::Property { access, .. }
            | AppleOperation::StaticProperty { access, .. }
            | AppleOperation::Subscript { access, .. } => *access == Access::Get,
            AppleOperation::Upcast
            | AppleOperation::Downcast
            | AppleOperation::Identical
            | AppleOperation::Identity
            | AppleOperation::Detect(_)
            | AppleOperation::DetectAvailable => false,
        };
        if completion == Completion::Awaited && !awaitable {
            self.error(
                span,
                "rydshift: `async` is said of what Swift awaits: a call, or a property or a subscript read",
            );
            return None;
        }
        Some(AppleItem::Binding(AppleBinding {
            operation,
            throws,
            isolation,
            availability,
            module,
            delivery,
            builders,
            measured,
            completion,
        }))
    }

    /// `name(label:_:)`, a method's name with its labels, or `name` alone, a property's.
    pub(super) fn spelled_or_named(&self, text: &str, span: Span) -> Option<Named> {
        if is_identifier(text) {
            return Some(Named {
                name: text.to_owned(),
                labels: None,
            });
        }
        let spelled = self.spelled(text, span)?;
        Some(Named {
            name: spelled.name,
            labels: Some(spelled.labels),
        })
    }

    /// `name(label:_:)`: a name and the label of each argument.
    pub(super) fn spelled(&self, text: &str, span: Span) -> Option<Spelled> {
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
}
