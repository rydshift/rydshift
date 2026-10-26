//! A trait of the crate's is a protocol its impls' witnesses conform to: its `Value` is the
//! trait's `Self`, and each method is a static requirement taking the receiver first. Its default
//! methods are an extension of the protocol, in which the witness of the trait's own bound is
//! `Self`, so a default method calls the methods of whichever impl it is the default of.

use rydshift_ir::item::{Trait, TraitMethod};

use super::{Member, Placed};
use crate::ModuleCodegen;
use crate::generics::{own_bound, runtime_bound};
use crate::runtime::panic_type;
use crate::swift::{Declaration, Function as SwiftFunction, Param};

impl<'ir> ModuleCodegen<'ir> {
    pub(crate) fn trait_protocol(&self, trait_item: &'ir Trait) -> Option<Vec<Placed>> {
        let span = self.symbol_span(trait_item.symbol);
        let Some(place) = span else {
            self.error_unplaced("rydshift: a trait with no place in the source");
            return None;
        };
        if trait_item
            .generics
            .params
            .iter()
            .any(|param| !param.id.is_self)
        {
            return self.unsupported(span, "a generic trait");
        }
        if !trait_item.associated_types.is_empty() || !trait_item.associated_constants.is_empty() {
            return self.unsupported(span, "a trait with associated types or constants");
        }
        if trait_item
            .supertraits
            .iter()
            .any(|supertrait| runtime_bound(supertrait.trait_id))
        {
            return self.unsupported(span, "a trait with supertraits");
        }
        let Some(own) = own_bound(trait_item) else {
            self.error(place, "rydshift: a trait without its bound of `Self`");
            return None;
        };
        let Some(name) = self
            .context
            .krate
            .symbols
            .get(trait_item.symbol)
            .map(|symbol| symbol.name.clone())
        else {
            self.error(place, "rydshift: a trait the symbol table does not name");
            return None;
        };
        let mut members = vec![Declaration::AssociatedType {
            name: "Value".to_owned(),
        }];
        let mut defaults = Vec::new();
        self.self_bound.set(Some(own));
        for method in &trait_item.methods {
            if let Some(requirement) = self.requirement(method) {
                members.push(requirement);
            }
            if let Some(default) = &method.default
                && let Some(function) =
                    self.function(default, Member::TraitDefault(&trait_item.generics))
            {
                defaults.push(function);
            }
        }
        self.self_bound.set(None);
        let mut placed = vec![Placed::Member(Declaration::Protocol { name, members })];
        if !defaults.is_empty() {
            let Some(path) = self
                .context
                .index
                .path(self.context.krate, trait_item.symbol)
            else {
                self.error(place, "rydshift: a trait the Swift back end cannot name");
                return None;
            };
            placed.push(Placed::FileScope(Declaration::Extension {
                path,
                members: defaults,
            }));
        }
        Some(placed)
    }

    /// The requirement of the trait's protocol `method` is.
    fn requirement(&self, method: &'ir TraitMethod) -> Option<Declaration> {
        let span = self.symbol_span(method.symbol);
        if !method.generics.params.is_empty()
            || method
                .generics
                .bounds
                .iter()
                .any(|bound| runtime_bound(bound.trait_id))
        {
            return self.unsupported(span, "a generic method of a trait");
        }
        let Some(name) = self
            .context
            .krate
            .symbols
            .get(method.symbol)
            .map(|symbol| symbol.name.clone())
        else {
            self.error_unplaced("rydshift: a method the symbol table does not name");
            return None;
        };
        let mut params = Vec::new();
        for (position, ty) in method.params.iter().enumerate() {
            params.push(Param {
                label: None,
                name: format!("param{position}"),
                ty: self.swift_type(ty, span)?,
                inout: false,
            });
        }
        Some(Declaration::Function(SwiftFunction {
            name,
            is_static: true,
            generics: Vec::new(),
            params,
            throws: Some(panic_type()),
            output: self.swift_type(&method.output, span)?,
            requirements: Vec::new(),
            body: None,
        }))
    }
}
