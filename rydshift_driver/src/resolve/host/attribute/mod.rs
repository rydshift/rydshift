//! A platform's attribute (`#[rydshift_tool::web(..)]`), read once from rustc into what it says of
//! its item.

mod web;

use rustc_ast::MetaItemInner;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::TyCtxt;
use rustc_span::{Span, Symbol};

use crate::resolve::Resolver;
pub(in crate::resolve) use web::{Binding, HostItem, HostTypeKind};

/// The path of each platform's attribute: `rydshift_tool::web`.
const PATHS: [[&str; 2]; 1] = [["rydshift_tool", "web"]];

/// Whether `def_id` carries a platform's attribute.
pub(in crate::resolve) fn has_host_attribute(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    PATHS.iter().any(|path| {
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
    ) -> Vec<([&'static str; 2], &'tcx rustc_attr_ir::Attribute)> {
        PATHS
            .into_iter()
            .flat_map(|path| {
                self.tcx
                    .get_attrs_by_path(def_id, &path.map(Symbol::intern))
                    .map(|attribute| (path, attribute))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    fn read_host_item(&self, def_id: DefId) -> Option<HostItem> {
        let attributes = self.attributes(def_id);
        let (path, attribute) = *attributes.first()?;
        if let Some((_, second)) = attributes.get(1) {
            self.error(second.span(), "rydshift: an item has one host attribute");
        }
        Some(
            self.parsed(def_id, path, attribute)
                .unwrap_or(HostItem::Rejected),
        )
    }

    /// What `attribute` says of `def_id`, or `None` once it is reported that it says nothing.
    fn parsed(
        &self,
        def_id: DefId,
        [tool, platform]: [&str; 2],
        attribute: &rustc_attr_ir::Attribute,
    ) -> Option<HostItem> {
        let Some(list) = attribute.meta_item_list() else {
            self.error(
                attribute.span(),
                format!("rydshift: a host attribute is a list: `{tool}::{platform}(..)`"),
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
