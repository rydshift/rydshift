//! A trait of the crate's is a protocol its impl witnesses conform to. Its `Value` is `Self`, and
//! each method is a static requirement. Method const parameters are generic `ConstValue` types.
//! Each trait type parameter and associated type is an associated type of the protocol,
//! beside the witness of each bound the trait or an associated type declares that is no marker
//! (`witnesses/associated.rs`), and each associated constant is a static requirement that makes
//! it. Its default methods and constants are an extension of the protocol, in which the witness of
//! the trait's own bound is `Self`, so a default calls the methods of whichever impl it is the
//! default of. A default handed the trait's constants or layouts is declared beside the
//! requirement it meets, which each impl that takes it writes, handing it what it gives the trait
//! and what its record holds (`defaults.rs`). A default drops held values through its witness.
//! A Rust associated type named `Value` takes a private stable name to avoid the protocol's name.
//! A trait that stands for a protocol of Swift's is a protocol as any other, with what makes an
//! adapter, or what conforms, of a value, and of its methods those the program calls.

use std::collections::BTreeSet;

use rydshift_ir::generics::{GenericParamKind, ProjectionEquality, TraitRef};
use rydshift_ir::host::HostProtocol;
use rydshift_ir::host::swift::conformance::ConformanceKind;
use rydshift_ir::item::{AssociatedConstantDeclaration, RequirementCaller, Trait, TraitMethod};
use rydshift_ir::symbol::SpanId;

use super::shims::requirement_shim;
use super::{Member, Placed};
use crate::SwiftCodegen;
use crate::drops::glues::{VALUE, drops_self, drops_trait_parameter};
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::own_bound;
use crate::host::witnesses_method;
use crate::swift::{Declaration, Param, Type as SwiftType};
use crate::witnesses::associated::{
    associated_bound_member, associated_drop, bound_member, copied,
};

use crate::witnesses::shared_impls::Witnessed;

mod declarations;
pub(crate) mod erased_associated;
pub(crate) mod forwarder;
mod names;
mod requirements;

use declarations::{associated_type, static_requirement};

impl<'ir> SwiftCodegen<'ir> {
    pub(crate) fn trait_protocol(&self, trait_item: &'ir Trait) -> Option<Vec<Placed>> {
        let span = self.symbol_span(trait_item.symbol);
        let Some(place) = span else {
            self.error_unplaced("rydshift: a trait with no place in the source");
            return None;
        };
        let Some(own) = own_bound(trait_item) else {
            self.error(place, "rydshift: a trait without its bound of `Self`");
            return None;
        };
        let Some(name) = self.symbol_name(trait_item.symbol) else {
            self.error(place, "rydshift: a trait the symbol table does not name");
            return None;
        };
        if trait_item.host.is_some()
            && (!trait_item.associated_types.is_empty()
                || !trait_item.associated_constants.is_empty())
        {
            self.error(
                place,
                "rydshift: a host protocol reached the Swift back end with associated types or constants the resolver rejects",
            );
            return None;
        }
        self.trait_scoped(trait_item, own, || {
            self.protocol_declarations(trait_item, name, own, place)
        })
    }

    /// Whether the witnesses of `trait_item` have its method `method`: of a trait that stands for a
    /// protocol of Swift's, each the program calls of a type its impls are of.
    pub(crate) fn declares_method(&self, trait_item: &Trait, method: &TraitMethod) -> bool {
        trait_item.host.is_none()
            || witnesses_method(trait_item, method) && self.context.items.includes(method.symbol)
    }

    /// What the protocol of `trait_item` has beside its methods where the trait stands for a
    /// protocol of Swift's: what makes an adapter, or what conforms, of a value.
    fn host_members(&self, trait_item: &Trait, place: SpanId) -> Option<Vec<Declaration>> {
        match &trait_item.host {
            None => Some(Vec::new()),
            Some(HostProtocol::Swift(conformance)) => match conformance.kind {
                ConformanceKind::Adapter => {
                    Some(vec![self.adapter_requirement(conformance, place)?])
                }
                ConformanceKind::Direct => self.content_members(conformance, place),
            },
        }
    }

    /// What `make` makes where the bounds of `trait_item` are in scope, as they are in its
    /// protocol: its own, at `own`, the witness that is `Self`.
    pub(super) fn trait_scoped<Made>(
        &self,
        trait_item: &'ir Trait,
        own: usize,
        make: impl FnOnce() -> Made,
    ) -> Made {
        let outer_renamed = self
            .renamed
            .replace(self.trait_parameter_renames(trait_item));
        let outer_bounds = self.bounds.replace(
            trait_item
                .generics
                .bounds
                .iter()
                .cloned()
                .enumerate()
                .collect(),
        );
        let outer_erased = self
            .erased
            .replace(erased(&trait_item.generics, ErasedOf::Parent));
        let outer_own = self.self_bound.replace(Some(own));
        let made = make();
        self.bounds.replace(outer_bounds);
        self.erased.replace(outer_erased);
        self.self_bound.set(outer_own);
        self.renamed.replace(outer_renamed);
        made
    }

    /// The protocol of `trait_item`, named `name`, whose own bound is at `own`, and the extension
    /// that holds its defaults.
    fn protocol_declarations(
        &self,
        trait_item: &'ir Trait,
        name: String,
        own: usize,
        place: SpanId,
    ) -> Option<Vec<Placed>> {
        let mut members = self.protocol_requirements(trait_item, own, place)?;
        members.extend(self.host_members(trait_item, place)?);
        let witnesses = match &trait_item.host {
            Some(HostProtocol::Swift(conformance))
                if conformance.kind == ConformanceKind::Direct =>
            {
                self.platform_witnesses(trait_item, &name, conformance, &members, place)?
            }
            Some(HostProtocol::Swift(_)) | None => Vec::new(),
        };
        let mut defaults = Vec::new();
        for constant in &trait_item.associated_constants {
            if let Some(default) = &constant.default
                && let Some(function) = self.associated_constant(default)
            {
                defaults.push(function);
            }
        }
        for method in &trait_item.methods {
            if let Some(default) = &method.default
                && self.declares_method(trait_item, method)
                && let Some(function) = self.function(default, Member::TraitDefault(trait_item))
            {
                defaults.extend(self.caller_members(&function, method.caller, default.caller)?);
                defaults.push(function);
            }
        }
        let glue = drops_self(trait_item).then(|| SwiftCodegen::default_glue_declaration(&name));
        let parameter_glues: Vec<_> = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self && drops_trait_parameter(trait_item, &param.id))
            .map(|param| {
                SwiftCodegen::member_glue_declaration(&name, &self.parameter_name(&param.id))
            })
            .collect();
        let mut associated_glues = Vec::new();
        for associated in &trait_item.associated_types {
            if copied(associated) || associated.has_own_generics {
                continue;
            }
            let Some(associated_name) = self.associated_name(&associated.id) else {
                self.error(
                    place,
                    "rydshift: an associated type the symbol table does not name",
                );
                return None;
            };
            associated_glues.push(SwiftCodegen::member_glue_declaration(
                &name,
                &associated_name,
            ));
        }
        let given_glues = SwiftCodegen::self_projection_glues(&name, trait_item);
        let associated_projection_glues =
            self.associated_projection_glues(&name, trait_item, place);
        let erased_enums = self.erased_associated_enums(&name, trait_item, place)?;
        let mut placed = vec![Placed::Member(Declaration::Protocol {
            name,
            primary_associated: Vec::new(),
            conforms: Vec::new(),
            requirements: Vec::new(),
            members,
        })];

        placed.extend(witnesses);
        placed.extend(glue.map(Placed::Member));
        placed.extend(parameter_glues.into_iter().map(Placed::Member));
        placed.extend(associated_glues.into_iter().map(Placed::Member));
        placed.extend(given_glues.into_iter().map(Placed::Member));
        placed.extend(associated_projection_glues.into_iter().map(Placed::Member));
        placed.extend(erased_enums.into_iter().map(Placed::Member));
        placed.extend(self.trait_object(trait_item));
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
                requirements: Vec::new(),
                members: defaults,
            }));
        }
        Some(placed)
    }

    /// The members of the protocol of `trait_item`, whose own bound is at `own`: its associated
    /// types, the requirement that makes each associated constant, and each method's, beside the
    /// entry of one some impl tracks without a location.
    pub(super) fn protocol_requirements(
        &self,
        trait_item: &'ir Trait,
        own: usize,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut members = self.associated_declarations(trait_item, own, place)?;
        for constant in &trait_item.associated_constants {
            if let Some(requirement) = self.constant_requirement(constant, place) {
                members.push(requirement);
            }
        }
        for method in &trait_item.methods {
            if self.declares_method(trait_item, method)
                && let Some(requirement) = self.requirement(method, trait_item)
            {
                // A trait object calls a method only some impl tracks without a location.
                if method.caller == RequirementCaller::ImplTracked {
                    members.extend(
                        requirement_shim(&requirement)
                            .map(|shim| self.isolated_requirement(method.symbol, shim)),
                    );
                }
                members.push(self.isolated_requirement(method.symbol, requirement));
            }
        }
        Some(members)
    }

    /// The associated types of the protocol of `trait_item`: `Value`, each type parameter, each
    /// associated type with the witnesses of its bounds and the requirement that drops a value of
    /// it, and the witness of each of the trait's bounds but its own, at `own`.
    fn associated_declarations(
        &self,
        trait_item: &'ir Trait,
        own: usize,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut value = Vec::new();
        let mut types = Vec::new();
        let mut drops = Vec::new();
        let mut names = vec!["Value".to_owned()];
        for param in trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
        {
            let name = self.parameter_name(&param.id);
            names.push(name.clone());
            types.push(associated_type(name, None, Vec::new()));
            if drops_trait_parameter(trait_item, &param.id) {
                drops.push(static_requirement(
                    associated_drop(&self.parameter_name(&param.id)),
                    vec![Param {
                        escaping: true,
                        label: None,
                        name: "param0".to_owned(),
                        ty: SwiftType::named(&self.parameter_name(&param.id), &[]),
                        inout: false,
                    }],
                    SwiftType::unit(),
                ));
            }
        }
        for declaration in &trait_item.associated_types {
            // A type generic over parameters of its own has no form among a protocol's
            // associated types: generic code holds a value of it as `Any`, and the impl's witness
            // gives its glue and the witness of each of its bounds at its arguments.
            if declaration.has_own_generics {
                let Some(name) = self.associated_name(&declaration.id) else {
                    self.error(
                        place,
                        "rydshift: an associated type the symbol table does not name",
                    );
                    return None;
                };
                drops.extend(self.erased_associated_requirements(declaration, &name, place)?);
                continue;
            }
            let Some(name) = self.associated_name(&declaration.id) else {
                self.error(
                    place,
                    "rydshift: an associated type the symbol table does not name",
                );
                return None;
            };
            let mut requirements = Vec::new();
            let mut witnesses = Vec::new();
            for (position, bound) in declaration.bounds.iter().enumerate() {
                requirements.extend(self.atomic_requirements(bound, place)?);
                if self.witnessed(bound) {
                    let member = associated_bound_member(&name, position);
                    names.push(member.clone());
                    witnesses.push(self.bound_declaration(
                        member,
                        bound,
                        &declaration.projections,
                        place,
                    )?);
                }
            }
            names.push(name.clone());
            let default = match &declaration.default {
                Some(ty) => Some(self.swift_type(ty, Some(place))?),
                None => None,
            };
            types.push(associated_type(name.clone(), default, requirements));
            types.extend(witnesses);
            if !copied(declaration) {
                drops.push(static_requirement(
                    associated_drop(&name),
                    vec![Param {
                        escaping: true,
                        label: None,
                        name: "param0".to_owned(),
                        ty: SwiftType::named(&name, &[]),
                        inout: false,
                    }],
                    SwiftType::unit(),
                ));
            }
        }
        let mut scope: Vec<(String, Witnessed)> = self
            .associated_type_bounds(trait_item)?
            .into_iter()
            .map(|(member, bound)| {
                let witness = SwiftType::named(&member, &[]);
                (
                    member,
                    Witnessed {
                        witness,
                        bound: bound.clone(),
                    },
                )
            })
            .collect();
        for (position, bound) in trait_item.generics.bounds.iter().enumerate() {
            if position == own {
                continue;
            }
            value.extend(self.atomic_requirements(bound, place)?);
            if self.witnessed(bound) {
                let member = bound_member(position);
                names.push(member.clone());
                let declaration = self.bound_declaration(
                    member.clone(),
                    bound,
                    &trait_item.generics.projections,
                    place,
                )?;
                scope.push((
                    member.clone(),
                    Witnessed {
                        witness: SwiftType::named(&member, &[]),
                        bound: bound.clone(),
                    },
                ));
                types.push(declaration);
            }
        }
        // Each impl two of them name is one, declared where the later is.
        let (members, scope): (Vec<String>, Vec<Witnessed>) = scope.into_iter().unzip();
        for (from, shared) in
            self.shared_impls(&[], &scope, trait_item.generics.bounds.get(own), place)?
        {
            let member = members.get(from);
            let declared = types.iter_mut().find_map(|declaration| match declaration {
                Declaration::AssociatedType {
                    name, requirements, ..
                } if Some(&*name) == member => Some(requirements),
                _ => None,
            });
            if let Some(requirements) = declared {
                requirements.push(shared);
            }
        }
        debug_assert!({
            let mut seen = BTreeSet::new();
            names.iter().all(|name| seen.insert(name.as_str()))
        });
        // Each impl's witness drops a value of `Self` that a default holds.
        if drops_self(trait_item) {
            drops.push(static_requirement(
                associated_drop(VALUE),
                vec![Param {
                    escaping: true,
                    label: None,
                    name: "param0".to_owned(),
                    ty: SwiftType::named(VALUE, &[]),
                    inout: false,
                }],
                SwiftType::unit(),
            ));
        }
        // And so does it what the trait's bounds on `Self` give that a default holds.
        drops.extend(Self::self_projection_requirements(trait_item));
        drops.extend(self.associated_projection_requirements(trait_item, place));
        let mut declarations = vec![associated_type(VALUE.to_owned(), None, value)];
        declarations.extend(types);
        declarations.extend(drops);
        Some(declarations)
    }

    /// `associatedtype member`, the witness of `bound`, with what `projections` fix of it.
    pub(crate) fn bound_declaration(
        &self,
        member: String,
        bound: &TraitRef,
        projections: &[ProjectionEquality],
        place: SpanId,
    ) -> Option<Declaration> {
        let witness = SwiftType::named(&member, &[]);
        Some(Declaration::AssociatedType {
            conforms: Some(self.witness_protocol(bound.trait_id, place)?),
            default: None,
            requirements: self.bound_requirements(&witness, bound, projections, place)?,
            name: member,
        })
    }

    /// The static requirement that makes the associated constant `constant`.
    fn constant_requirement(
        &self,
        constant: &'ir AssociatedConstantDeclaration,
        place: SpanId,
    ) -> Option<Declaration> {
        let span = self.symbol_span(constant.symbol).unwrap_or(place);
        let Some(name) = self.symbol_name(constant.symbol) else {
            self.error(span, "rydshift: a constant the symbol table does not name");
            return None;
        };
        Some(static_requirement(
            name,
            Vec::new(),
            self.swift_type(&constant.ty, Some(span))?,
        ))
    }
}
