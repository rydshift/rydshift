//! A trait of the crate's is a protocol its impls' witnesses conform to: its `Value` is the
//! trait's `Self`, and each method is a static requirement taking the receiver first. Its default
//! methods are an extension of the protocol, in which the witness of the trait's own bound is
//! `Self`, so a default method calls the methods of whichever impl it is the default of.

use rydshift_ir::generics::Generics;
use rydshift_ir::host::HostProtocol;
use rydshift_ir::host::swift::conformance::ConformanceKind;
use rydshift_ir::item::{Trait, TraitMethod};

use super::{Member, Placed};
use crate::SwiftCodegen;
use crate::generics::{erased, own_bound};
use crate::runtime::panic_type;
use crate::swift::{Declaration, Function as SwiftFunction, Param};

impl<'ir> SwiftCodegen<'ir> {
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
            .any(|supertrait| self.witnessed(supertrait.trait_id))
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
        // A trait that stands for a protocol of Swift's has only what makes an adapter, or
        // nothing where types conform to the protocol themselves.
        if let Some(HostProtocol::Swift(conformance)) = &trait_item.host {
            return Some(match conformance.kind {
                ConformanceKind::Adapter => vec![Placed::Member(self.adapter_protocol(
                    name,
                    conformance,
                    place,
                )?)],
                ConformanceKind::Direct => Vec::new(),
            });
        }
        let mut members = vec![Declaration::AssociatedType {
            name: "Value".to_owned(),
        }];
        let mut defaults = Vec::new();
        self.self_bound.set(Some(own));
        for method in &trait_item.methods {
            if let Some(requirement) = self.requirement(method, &trait_item.generics) {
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

    /// The requirement of the trait's protocol `method` is: generic at the method's own type
    /// parameters and the witnesses of its bounds, numbered after the trait's as a default
    /// method numbers them, so an impl's method and the default both meet it.
    fn requirement(&self, method: &'ir TraitMethod, parent: &'ir Generics) -> Option<Declaration> {
        let mut functions = erased(parent);
        functions.extend(erased(&method.generics));
        let previous = self.erased.replace(functions);
        let declared = self.declared_requirement(method, parent);
        self.erased.replace(previous);
        declared
    }

    fn declared_requirement(
        &self,
        method: &'ir TraitMethod,
        parent: &'ir Generics,
    ) -> Option<Declaration> {
        let span = self.symbol_span(method.symbol);
        let Some(place) = span else {
            self.error_unplaced("rydshift: a method of a trait with no place in the source");
            return None;
        };
        let mut witnesses = self.type_parameters(&method.generics);
        self.bound_witnesses(&method.generics, parent.bounds.len(), place, &mut witnesses)?;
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
        params.extend(witnesses.params);
        Some(Declaration::Function(SwiftFunction {
            name,
            is_static: true,
            generics: witnesses.generics,
            params,
            throws: Some(panic_type()),
            output: self.swift_type(&method.output, span)?,
            requirements: witnesses.requirements,
            body: None,
        }))
    }
}
