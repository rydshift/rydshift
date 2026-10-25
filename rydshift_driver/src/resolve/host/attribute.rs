//! `#[rydshift::host(..)]`, read once from rustc into what it says of its item.

use rustc_ast::MetaItemInner;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_span::{Span, Symbol};
use rydshift_ir::host::{
    ArgumentProbe, Detection, ExceptionTest, HostOperation, RuntimeOperation, UnionTest,
};
use rydshift_ir::types::HostClass;

use super::super::Resolver;

/// The path of the attribute: `rydshift::host`.
const HOST_PATH: [&str; 2] = ["rydshift", "host"];

/// What a host attribute says of the item it is on.
#[derive(Clone, Debug)]
pub(in crate::resolve) enum HostItem {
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
    /// An attribute that was reported as meaning nothing. Its item is left out, and nothing
    /// more is said of it.
    Rejected,
}

#[derive(Clone, Debug)]
pub(in crate::resolve) enum HostTypeKind {
    Interface(String),
    Value,
    Function,
    Promise,
    /// A side of a worker: a runtime class over the types of its messages.
    Worker(HostClass),
}

/// A function that is an operation on the platform.
#[derive(Clone, Debug)]
pub(in crate::resolve) struct Binding {
    pub operation: HostOperation,
    /// It returns `Result<T, E>`, `E` what it throws.
    pub throws: bool,
    /// It returns a future over the platform's promise.
    pub promise: bool,
    /// Its last parameter is a slice whose elements are handed as separate arguments.
    pub variadic: bool,
}

/// One entry of an attribute: a word, or a key with a string.
struct Entry {
    key: Symbol,
    value: Value,
    span: Span,
}

enum Value {
    Word,
    Text(String),
}

impl<'tcx> Resolver<'tcx> {
    /// What `#[rydshift::host(..)]` says of `def_id`, when it has one. Read once.
    pub(in crate::resolve) fn host_item(&self, def_id: DefId) -> Option<HostItem> {
        if let Some(known) = self.host_items.borrow().get(&def_id) {
            return known.clone();
        }
        let read = self.read_host_item(def_id);
        self.host_items.borrow_mut().insert(def_id, read.clone());
        read
    }

    /// Reads every host attribute of the crate, the fields and variants of its types too, so
    /// that one that means nothing is an error whether anything reads its item or not. Each is
    /// reported in the module of its item.
    pub(in crate::resolve) fn read_host_attributes(&self) {
        let current = self.current.get();
        for def_id in self.tcx.hir_crate_items(()).definitions() {
            let module = self.tcx.parent_module_from_def_id(def_id).to_local_def_id();
            self.current.set(self.module_of(module));
            let mut read = vec![def_id.to_def_id()];
            if matches!(
                self.tcx.def_kind(def_id),
                DefKind::Struct | DefKind::Enum | DefKind::Union
            ) {
                let adt = self.tcx.adt_def(def_id);
                read.extend(adt.variants().iter().map(|variant| variant.def_id));
                read.extend(adt.all_fields().map(|field| field.did));
            }
            for item in read {
                if self
                    .tcx
                    .get_attrs_by_path(item, &HOST_PATH.map(Symbol::intern))
                    .next()
                    .is_some()
                {
                    self.host_item(item);
                }
            }
        }
        self.current.set(current);
    }

    fn read_host_item(&self, def_id: DefId) -> Option<HostItem> {
        let path = HOST_PATH.map(Symbol::intern);
        let mut attributes = self.tcx.get_attrs_by_path(def_id, &path);
        let attribute = attributes.next()?;
        if let Some(second) = attributes.next() {
            self.error(second.span(), "rydshift: an item has one host attribute");
        }
        Some(self.parsed(def_id, attribute).unwrap_or(HostItem::Rejected))
    }

    /// What `attribute` says of `def_id`, or `None` once it is reported that it says nothing.
    fn parsed(&self, def_id: DefId, attribute: &rustc_attr_ir::Attribute) -> Option<HostItem> {
        let Some(list) = attribute.meta_item_list() else {
            self.error(
                attribute.span(),
                "rydshift: a host attribute is a list: `rydshift::host(..)`",
            );
            return None;
        };
        let entries = self.entries(&list)?;
        match self.tcx.def_kind(def_id) {
            DefKind::Struct => self.struct_item(&entries, attribute.span()),
            DefKind::Enum => self.enum_item(&entries, attribute.span()),
            DefKind::Field => self.field_item(&entries, attribute.span()),
            DefKind::Variant => self.variant_item(&entries, attribute.span()),
            DefKind::Trait => self.trait_item(&entries, attribute.span()),
            DefKind::Fn | DefKind::AssocFn => self.binding(&entries, attribute.span()),
            _ => {
                self.error(
                    attribute.span(),
                    "rydshift: a host attribute is on a struct, an enum, a field, a variant, a trait or a function",
                );
                None
            }
        }
    }

    fn entries(&self, list: &[MetaItemInner]) -> Option<Vec<Entry>> {
        list.iter().map(|inner| self.entry(inner)).collect()
    }

    fn entry(&self, inner: &MetaItemInner) -> Option<Entry> {
        let span = inner.span();
        let Some(key) = inner.name() else {
            self.error(
                span,
                "rydshift: a host attribute holds words and `key = \"text\"`",
            );
            return None;
        };
        let value = if inner.is_word() {
            Value::Word
        } else if let Some(text) = inner.value_str() {
            Value::Text(text.to_string())
        } else {
            self.error(
                span,
                "rydshift: a host attribute holds words and `key = \"text\"`",
            );
            return None;
        };
        Some(Entry { key, value, span })
    }

    /// The one entry a struct, an enum, a field, a variant or a trait has.
    fn single<'entries>(&self, entries: &'entries [Entry], span: Span) -> Option<&'entries Entry> {
        match entries {
            [entry] => Some(entry),
            _ => {
                self.error(span, "rydshift: this host attribute holds one entry");
                None
            }
        }
    }

    fn struct_item(&self, entries: &[Entry], span: Span) -> Option<HostItem> {
        let entry = self.single(entries, span)?;
        Some(match (entry.key.as_str(), &entry.value) {
            ("interface", Value::Text(name)) => {
                HostItem::Type(HostTypeKind::Interface(name.clone()))
            }
            ("value", Value::Word) => HostItem::Type(HostTypeKind::Value),
            ("function", Value::Word) => HostItem::Type(HostTypeKind::Function),
            ("promise", Value::Word) => HostItem::Type(HostTypeKind::Promise),
            ("worker", Value::Word) => HostItem::Type(HostTypeKind::Worker(HostClass::Worker)),
            ("worker_scope", Value::Word) => {
                HostItem::Type(HostTypeKind::Worker(HostClass::WorkerScope))
            }
            ("dictionary", Value::Word) => HostItem::Dictionary,
            ("token", Value::Word) => HostItem::Token,
            ("detected", Value::Word) => HostItem::Detected,
            ("arguments", Value::Word) => HostItem::Arguments,
            ("dom_exception", Value::Text(name)) => {
                HostItem::Exception(ExceptionTest::DomException(name.clone()))
            }
            ("error", Value::Text(name)) => HostItem::Exception(ExceptionTest::Error(name.clone())),
            _ => return self.unknown(entry, "a struct"),
        })
    }

    fn enum_item(&self, entries: &[Entry], span: Span) -> Option<HostItem> {
        let entry = self.single(entries, span)?;
        Some(match (entry.key.as_str(), &entry.value) {
            ("enumeration", Value::Word) => HostItem::Enumeration,
            ("union", Value::Word) => HostItem::Union,
            ("exceptions", Value::Word) => HostItem::Exceptions,
            _ => return self.unknown(entry, "an enum"),
        })
    }

    fn field_item(&self, entries: &[Entry], span: Span) -> Option<HostItem> {
        let entry = self.single(entries, span)?;
        match (entry.key.as_str(), &entry.value) {
            ("member", Value::Text(name)) => Some(HostItem::Member(name.clone())),
            _ => self.unknown(entry, "a field"),
        }
    }

    fn variant_item(&self, entries: &[Entry], span: Span) -> Option<HostItem> {
        let entry = self.single(entries, span)?;
        Some(match (entry.key.as_str(), &entry.value) {
            ("value", Value::Text(text)) => HostItem::Value(text.clone()),
            ("instance_of", Value::Text(name)) => {
                HostItem::Test(UnionTest::InstanceOf(name.clone()))
            }
            ("type_of", Value::Text(name)) => HostItem::Test(UnionTest::TypeOf(name.clone())),
            ("dom_exception", Value::Text(name)) => {
                HostItem::Exception(ExceptionTest::DomException(name.clone()))
            }
            ("error", Value::Text(name)) => HostItem::Exception(ExceptionTest::Error(name.clone())),
            _ => return self.unknown(entry, "a variant"),
        })
    }

    fn trait_item(&self, entries: &[Entry], span: Span) -> Option<HostItem> {
        let entry = self.single(entries, span)?;
        match (entry.key.as_str(), &entry.value) {
            ("handles", Value::Word) => Some(HostItem::Handles),
            _ => self.unknown(entry, "a trait"),
        }
    }

    fn binding(&self, entries: &[Entry], span: Span) -> Option<HostItem> {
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
                ("method", Value::Text(name)) => HostOperation::Method(name.clone()),
                ("getter", Value::Text(name)) => HostOperation::Getter(name.clone()),
                ("setter", Value::Text(name)) => HostOperation::Setter(name.clone()),
                ("static_method", Value::Text(path)) => {
                    let (interface, member) = self.member_path(path, entry.span)?;
                    HostOperation::StaticMethod { interface, member }
                }
                ("static_getter", Value::Text(path)) => {
                    let (interface, member) = self.member_path(path, entry.span)?;
                    HostOperation::StaticGetter { interface, member }
                }
                ("constructor", Value::Text(name)) => HostOperation::Constructor(name.clone()),
                ("global", Value::Text(name)) => HostOperation::Global(name.clone()),
                ("namespace", Value::Text(path)) => {
                    let (namespace, member) = self.member_path(path, entry.span)?;
                    HostOperation::Namespace { namespace, member }
                }
                ("upcast", Value::Word) => HostOperation::Upcast,
                ("instance_of", Value::Text(name)) => HostOperation::InstanceOf(name.clone()),
                ("same", Value::Word) => HostOperation::Same,
                ("identity", Value::Word) => HostOperation::Identity,
                ("runtime", Value::Text(name)) => match RuntimeOperation::parse(name) {
                    Some(runtime) => HostOperation::Runtime(runtime),
                    None => {
                        self.error(
                            entry.span,
                            format!("rydshift: the runtime has no host operation `{name}`"),
                        );
                        return None;
                    }
                },
                ("detect_global", Value::Text(name)) => {
                    HostOperation::Detect(Detection::Global(name.clone()))
                }
                ("detect_member", Value::Text(path)) => {
                    let (interface, member) = self.member_path(path, entry.span)?;
                    HostOperation::Detect(Detection::Member { interface, member })
                }
                ("detect_static", Value::Text(path)) => {
                    let (interface, member) = self.member_path(path, entry.span)?;
                    HostOperation::Detect(Detection::StaticMember { interface, member })
                }
                ("detect_arguments", Value::Text(text)) => HostOperation::Detect(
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
            Some(operation) => Some(HostItem::Binding(Binding {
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

    fn unknown<T>(&self, entry: &Entry, item: &str) -> Option<T> {
        self.error(
            entry.span,
            format!(
                "rydshift: `{}` is not a host attribute of {item}",
                entry.key.as_str()
            ),
        );
        None
    }
}
