//! `#[rydshift_tool::web(..)]`: what each entry says of the item it is on.

use rustc_span::Span;
use rydshift_ir::host::web::{
    ArgumentProbe, Detection, ExceptionTest, RuntimeOperation, UnionTest, WebClass, WebOperation,
};

use super::{Entry, Place, Value};
use crate::resolve::Resolver;

/// What `rydshift_tool::web` says of the item it is on.
#[derive(Clone, Debug)]
pub(in crate::resolve) enum WebItem {
    /// A struct whose values are the platform's own.
    Type(HostTypeKind),
    /// A struct whose fields are a platform object's members.
    Dictionary,
    /// A field of a dictionary: the platform's name for its member.
    Member(String),
    /// A fieldless enum whose variants are the platform's strings.
    Enumeration,
    /// A variant of an enumeration: its string.
    Value(String),
    /// An enum whose variants hold the types a platform value may be.
    Union,
    /// A variant of a union: how a value is told to be of it.
    Test(UnionTest),
    /// An enum of the exceptions a binding throws, a variant holding each.
    Exceptions,
    /// A struct holding one exception, or a variant of an enum of them: how it is told.
    Exception(ExceptionTest),
    /// A trait implemented only by host types: a value of a type bounded by it is the
    /// platform's own.
    Handles,
    /// A struct of `()` fields that proves a feature was detected, which no binding hands over.
    Token,
    /// A struct of a feature's token and a value only the engines with the feature take.
    Detected,
    /// A struct of an operation's arguments, each field one, which a binding takes last.
    Arguments,
    /// A function that is an operation on the platform.
    Binding(Binding),
}

#[derive(Clone, Debug)]
pub(in crate::resolve) enum HostTypeKind {
    Interface(String),
    Value,
    Function,
    Promise,
    /// A side of a worker: a runtime class over the types of its messages.
    Worker(WebClass),
}

/// A function that is an operation on the platform.
#[derive(Clone, Debug)]
pub(in crate::resolve) struct Binding {
    pub operation: WebOperation,
    /// It returns `Result<T, E>`, `E` what it throws.
    pub throws: bool,
    /// It returns a future over the platform's promise.
    pub promise: bool,
    /// Its last parameter is a slice whose elements are handed as separate arguments.
    pub variadic: bool,
}

impl<'tcx> Resolver<'tcx> {
    /// What `entries` say of an item at `place`.
    pub(super) fn web_item(&self, place: Place, entries: &[Entry], span: Span) -> Option<WebItem> {
        match place {
            Place::Struct => self.struct_item(entries, span),
            Place::Enum => self.enum_item(entries, span),
            Place::Field => self.field_item(entries, span),
            Place::Variant => self.variant_item(entries, span),
            Place::Trait => self.trait_item(entries, span),
            Place::Function => self.binding(entries, span),
        }
    }

    fn struct_item(&self, entries: &[Entry], span: Span) -> Option<WebItem> {
        let entry = self.single(entries, span)?;
        Some(match (entry.key.as_str(), &entry.value) {
            ("interface", Value::Text(name)) => {
                WebItem::Type(HostTypeKind::Interface(name.clone()))
            }
            ("value", Value::Word) => WebItem::Type(HostTypeKind::Value),
            ("function", Value::Word) => WebItem::Type(HostTypeKind::Function),
            ("promise", Value::Word) => WebItem::Type(HostTypeKind::Promise),
            ("worker", Value::Word) => WebItem::Type(HostTypeKind::Worker(WebClass::Worker)),
            ("worker_scope", Value::Word) => {
                WebItem::Type(HostTypeKind::Worker(WebClass::WorkerScope))
            }
            ("dictionary", Value::Word) => WebItem::Dictionary,
            ("token", Value::Word) => WebItem::Token,
            ("detected", Value::Word) => WebItem::Detected,
            ("arguments", Value::Word) => WebItem::Arguments,
            ("dom_exception", Value::Text(name)) => {
                WebItem::Exception(ExceptionTest::DomException(name.clone()))
            }
            ("error", Value::Text(name)) => WebItem::Exception(ExceptionTest::Error(name.clone())),
            _ => return self.unknown(entry, "a struct"),
        })
    }

    fn enum_item(&self, entries: &[Entry], span: Span) -> Option<WebItem> {
        let entry = self.single(entries, span)?;
        Some(match (entry.key.as_str(), &entry.value) {
            ("enumeration", Value::Word) => WebItem::Enumeration,
            ("union", Value::Word) => WebItem::Union,
            ("exceptions", Value::Word) => WebItem::Exceptions,
            _ => return self.unknown(entry, "an enum"),
        })
    }

    fn field_item(&self, entries: &[Entry], span: Span) -> Option<WebItem> {
        let entry = self.single(entries, span)?;
        match (entry.key.as_str(), &entry.value) {
            ("member", Value::Text(name)) => Some(WebItem::Member(name.clone())),
            _ => self.unknown(entry, "a field"),
        }
    }

    fn variant_item(&self, entries: &[Entry], span: Span) -> Option<WebItem> {
        let entry = self.single(entries, span)?;
        Some(match (entry.key.as_str(), &entry.value) {
            ("value", Value::Text(text)) => WebItem::Value(text.clone()),
            ("instance_of", Value::Text(name)) => {
                WebItem::Test(UnionTest::InstanceOf(name.clone()))
            }
            ("type_of", Value::Text(name)) => WebItem::Test(UnionTest::TypeOf(name.clone())),
            ("dom_exception", Value::Text(name)) => {
                WebItem::Exception(ExceptionTest::DomException(name.clone()))
            }
            ("error", Value::Text(name)) => WebItem::Exception(ExceptionTest::Error(name.clone())),
            _ => return self.unknown(entry, "a variant"),
        })
    }

    fn trait_item(&self, entries: &[Entry], span: Span) -> Option<WebItem> {
        let entry = self.single(entries, span)?;
        match (entry.key.as_str(), &entry.value) {
            ("handles", Value::Word) => Some(WebItem::Handles),
            _ => self.unknown(entry, "a trait"),
        }
    }

    fn binding(&self, entries: &[Entry], span: Span) -> Option<WebItem> {
        let mut operation = None;
        let (mut throws, mut promise, mut variadic) = (false, false, false);
        for entry in entries {
            let read = match (entry.key.as_str(), &entry.value) {
                ("throws", Value::Word) => {
                    throws = true;
                    continue;
                }
                ("promise", Value::Word) => {
                    promise = true;
                    continue;
                }
                ("variadic", Value::Word) => {
                    variadic = true;
                    continue;
                }
                ("method", Value::Text(name)) => WebOperation::Method(name.clone()),
                ("getter", Value::Text(name)) => WebOperation::Getter(name.clone()),
                ("setter", Value::Text(name)) => WebOperation::Setter(name.clone()),
                ("static_method", Value::Text(path)) => {
                    let (interface, member) = self.member_path(path, entry.span)?;
                    WebOperation::StaticMethod { interface, member }
                }
                ("static_getter", Value::Text(path)) => {
                    let (interface, member) = self.member_path(path, entry.span)?;
                    WebOperation::StaticGetter { interface, member }
                }
                ("constructor", Value::Text(name)) => WebOperation::Constructor(name.clone()),
                ("global", Value::Text(name)) => WebOperation::Global(name.clone()),
                ("namespace", Value::Text(path)) => {
                    let (namespace, member) = self.member_path(path, entry.span)?;
                    WebOperation::Namespace { namespace, member }
                }
                ("upcast", Value::Word) => WebOperation::Upcast,
                ("instance_of", Value::Text(name)) => WebOperation::InstanceOf(name.clone()),
                ("same", Value::Word) => WebOperation::Same,
                ("identity", Value::Word) => WebOperation::Identity,
                ("runtime", Value::Text(name)) => match RuntimeOperation::parse(name) {
                    Some(runtime) => WebOperation::Runtime(runtime),
                    None => {
                        self.error(
                            entry.span,
                            format!("rydshift: the runtime has no host operation `{name}`"),
                        );
                        return None;
                    }
                },
                ("detect_global", Value::Text(name)) => {
                    WebOperation::Detect(Detection::Global(name.clone()))
                }
                ("detect_member", Value::Text(path)) => {
                    let (interface, member) = self.member_path(path, entry.span)?;
                    WebOperation::Detect(Detection::Member { interface, member })
                }
                ("detect_static", Value::Text(path)) => {
                    let (interface, member) = self.member_path(path, entry.span)?;
                    WebOperation::Detect(Detection::StaticMember { interface, member })
                }
                ("detect_arguments", Value::Text(text)) => WebOperation::Detect(
                    Detection::Arguments(self.argument_probes(text, entry.span)?),
                ),
                _ => return self.unknown(entry, "a function"),
            };
            if operation.replace(read).is_some() {
                self.error(entry.span, "rydshift: a host binding has one operation");
                return None;
            }
        }
        match operation {
            Some(operation) => Some(WebItem::Binding(Binding {
                operation,
                throws,
                promise,
                variadic,
            })),
            None => {
                self.error(span, "rydshift: a host binding names its operation");
                None
            }
        }
    }

    /// `Interface.member`, split.
    fn member_path(&self, path: &str, span: Span) -> Option<(String, String)> {
        match path.split_once('.') {
            Some((interface, member))
                if !interface.is_empty() && !member.is_empty() && !member.contains('.') =>
            {
                Some((interface.to_string(), member.to_string()))
            }
            _ => {
                self.error(
                    span,
                    format!("rydshift: `{path}` is not of the form `Interface.member`"),
                );
                None
            }
        }
    }

    /// Probes, written as a JSON array: what the generator of the bindings writes for them.
    fn argument_probes(&self, text: &str, span: Span) -> Option<Vec<ArgumentProbe>> {
        let probes = match serde_json::from_str::<Vec<ArgumentProbe>>(text) {
            Ok(probes) => probes,
            Err(error) => {
                self.error(
                    span,
                    format!("rydshift: probes are not a list of them: {error}"),
                );
                return None;
            }
        };
        if probes.is_empty() {
            self.error(
                span,
                "rydshift: a feature detected by probes has one or more",
            );
            return None;
        }
        if probes
            .iter()
            .any(|probe| probe.route.is_empty() && probe.value.is_none())
        {
            self.error(
                span,
                "rydshift: a probe of an argument itself names the enumeration's value it hands",
            );
            return None;
        }
        Some(probes)
    }
}
