//! A platform's attribute (`#[rydshift_tool::web(..)]`, `#[rydshift_tool::apple(..)]`), read once
//! from rustc into what it says of its item.

mod apple;
mod web;

use rustc_ast::MetaItemInner;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::TyCtxt;
use rustc_span::{Span, Symbol};
use rydshift_ir::host::HostPlatform;

use crate::resolve::Resolver;
pub(in crate::resolve) use apple::AppleItem;
pub(in crate::resolve) use apple::binding::{Adapting, AppleBinding, AppleOperation};
pub(in crate::resolve) use web::{Binding, HostTypeKind, WebItem};

/// The path of each platform's attribute.
const PATHS: [(HostPlatform, [&str; 2]); 2] = [
    (HostPlatform::Web, ["rydshift_tool", "web"]),
    (HostPlatform::Apple, ["rydshift_tool", "apple"]),
];

/// What a platform's attribute says of the item it is on.
#[derive(Clone, Debug)]
pub(in crate::resolve) enum HostItem {
    Web(WebItem),
    Apple(AppleItem),
    /// An attribute that was reported as meaning nothing. Its item is left out, and nothing
    /// more is said of it.
    Rejected,
}

/// What kind of item an attribute is on.
#[derive(Clone, Copy)]
enum Place {
    Struct,
    Enum,
    Field,
    Variant,
    Trait,
    Function,
}

/// Whether `def_id` carries a platform's attribute.
pub(in crate::resolve) fn has_host_attribute(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    PATHS.iter().any(|(_, path)| {
        tcx.get_attrs_by_path(def_id, &path.map(Symbol::intern))
            .next()
            .is_some()
    })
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
    /// What a platform's attribute says of `def_id`, when it has one. Read once.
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
                if has_host_attribute(self.tcx, item) {
                    self.host_item(item);
                }
            }
        }
        self.current.set(current);
    }

    /// Every platform's attribute on `def_id`, with the path it was written by.
    fn attributes(
        &self,
        def_id: DefId,
    ) -> Vec<(
        HostPlatform,
        [&'static str; 2],
        &'tcx rustc_attr_ir::Attribute,
    )> {
        PATHS
            .into_iter()
            .flat_map(|(platform, path)| {
                self.tcx
                    .get_attrs_by_path(def_id, &path.map(Symbol::intern))
                    .map(|attribute| (platform, path, attribute))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    fn read_host_item(&self, def_id: DefId) -> Option<HostItem> {
        let attributes = self.attributes(def_id);
        let (platform, path, attribute) = *attributes.first()?;
        if let Some((_, _, second)) = attributes.get(1) {
            self.error(second.span(), "rydshift: an item has one host attribute");
        }
        Some(
            self.parsed(def_id, platform, path, attribute)
                .unwrap_or(HostItem::Rejected),
        )
    }

    /// What `attribute` says of `def_id`, or `None` once it is reported that it says nothing.
    fn parsed(
        &self,
        def_id: DefId,
        platform: HostPlatform,
        [tool, name]: [&str; 2],
        attribute: &rustc_attr_ir::Attribute,
    ) -> Option<HostItem> {
        let span = attribute.span();
        let Some(list) = attribute.meta_item_list() else {
            self.error(
                span,
                format!("rydshift: a host attribute is a list: `{tool}::{name}(..)`"),
            );
            return None;
        };
        let entries = self.entries(&list)?;
        let place = match self.tcx.def_kind(def_id) {
            DefKind::Struct => Place::Struct,
            DefKind::Enum => Place::Enum,
            DefKind::Field => Place::Field,
            DefKind::Variant => Place::Variant,
            DefKind::Trait => Place::Trait,
            DefKind::Fn | DefKind::AssocFn => Place::Function,
            _ => {
                self.error(
                    span,
                    "rydshift: a host attribute is on a struct, an enum, a field, a variant, a trait or a function",
                );
                return None;
            }
        };
        match platform {
            HostPlatform::Web => self.web_item(place, &entries, span).map(HostItem::Web),
            HostPlatform::Apple => self.apple_item(place, &entries, span).map(HostItem::Apple),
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
