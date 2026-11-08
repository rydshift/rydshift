//! A trait of the crate's is a protocol its impls' witnesses conform to: its `Value` is the
//! trait's `Self`, and each method is a static requirement taking the receiver first, and last
//! the drop of each of its own type parameters whose values it may drop (`generics/methods.rs`).
//! Each type parameter and associated type of the trait is an associated type of the protocol,
//! beside the witness of each bound the trait or an associated type declares that is no marker
//! (`witnesses/associated.rs`), and each associated constant is a static requirement that makes
//! it. Its default methods and constants are an extension of the protocol, in which the witness of
//! the trait's own bound is `Self`, so a default calls the methods of whichever impl it is the
//! default of. A default handed the trait's constants or layouts is declared beside the
//! requirement it meets, which each impl that takes it writes, handing it what it gives the trait
//! and what its record holds (`defaults.rs`); where a default holds a value of `Self` or a trait
//! type parameter, each witness drops one (`_dropValue` or `_drop<Parameter>`).

use std::collections::BTreeSet;

use rydshift_ir::generics::{GenericParamKind, ProjectionEquality, TraitRef};
use rydshift_ir::host::HostProtocol;
use rydshift_ir::host::swift::conformance::ConformanceKind;
use rydshift_ir::item::{AssociatedConstantDeclaration, RequirementCaller, Trait, TraitMethod};
use rydshift_ir::symbol::SpanId;

use super::inout::requirement_place;
use super::shims::requirement_shim;
use super::{Member, Placed};
use crate::SwiftCodegen;
use crate::body::locations::CALLER;
use crate::drops::glues::{
    VALUE, drop_glue_parameter, drops_parameter, drops_self, drops_trait_parameter,
};
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::{drop_glue_value_name, own_bound};
use crate::runtime::{Runtime, panics};
use crate::swift::{
    Declaration, Function as SwiftFunction, Param, Relation, Requirement, Type as SwiftType,
};
use crate::types::parameter;
use crate::witnesses::associated::{
    associated_bound_member, associated_drop, bound_member, copied,
};

mod declarations;
mod names;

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
        // A trait that stands for a protocol of Swift's has what witnesses its parameters and
        // supertraits beside what makes an adapter, or nothing where types conform themselves.
        if let Some(HostProtocol::Swift(conformance)) = &trait_item.host {
            if !trait_item.associated_types.is_empty()
                || !trait_item.associated_constants.is_empty()
            {
                self.error(
                    place,
                    "rydshift: a host protocol reached the Swift back end with associated types or constants the resolver rejects",
                );
                return None;
            }
            return Some(match conformance.kind {
                ConformanceKind::Adapter => self.trait_scoped(trait_item, own, || {
                    let members = self.associated_declarations(trait_item, own, place)?;
                    Some(vec![Placed::Member(self.adapter_protocol(
                        name,
                        conformance,
                        place,
                        members,
                    )?)])
                })?,
                ConformanceKind::Direct => Vec::new(),
            });
        }
        self.trait_scoped(trait_item, own, || {
            self.protocol_declarations(trait_item, name, own, place)
        })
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
        let mut members = self.associated_declarations(trait_item, own, place)?;
        let mut defaults = Vec::new();
        for constant in &trait_item.associated_constants {
            if let Some(requirement) = self.constant_requirement(constant, place) {
                members.push(requirement);
            }
            if let Some(default) = &constant.default
                && let Some(function) = self.associated_constant(default)
            {
                defaults.push(function);
            }
        }
        for method in &trait_item.methods {
            if let Some(requirement) = self.requirement(method, trait_item) {
                // A trait object calls a method only some impl tracks without a location.
                if method.caller == RequirementCaller::ImplTracked {
                    members.extend(requirement_shim(&requirement));
                }
                members.push(requirement);
            }
            if let Some(default) = &method.default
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
                SwiftCodegen::default_parameter_glue_declaration(
                    &name,
                    &self.parameter_name(&param.id),
                )
            })
            .collect();
        let mut associated_glues = Vec::new();
        for associated in &trait_item.associated_types {
            if copied(associated) {
                continue;
            }
            let Some(associated_name) = self.associated_name(&associated.id) else {
                self.error(
                    place,
                    "rydshift: an associated type the symbol table does not name",
                );
                return None;
            };
            associated_glues.push(SwiftCodegen::associated_glue_declaration(
                &name,
                &associated_name,
            ));
        }
        let given_glues = SwiftCodegen::self_projection_glues(&name, trait_item);
        let associated_projection_glues =
            self.associated_projection_glues(&name, trait_item, place);
        let mut placed = vec![Placed::Member(Declaration::Protocol {
            name,
            primary_associated: Vec::new(),
            conforms: Vec::new(),
            members,
        })];
        placed.extend(glue.map(Placed::Member));
        placed.extend(parameter_glues.into_iter().map(Placed::Member));
        placed.extend(associated_glues.into_iter().map(Placed::Member));
        placed.extend(given_glues.into_iter().map(Placed::Member));
        placed.extend(associated_projection_glues.into_iter().map(Placed::Member));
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

    /// The associated types of the protocol of `trait_item`: `Value`, which the trait's bounds by
    /// protocols of Swift's constrain, each type parameter, each associated type with the
    /// witnesses of its bounds and the requirement that drops a value of it, and the witness of
    /// each of the trait's bounds but its own, at `own`.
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
                if let Some(protocol) = self.direct_protocol(bound.trait_id) {
                    requirements.push(Requirement {
                        left: SwiftType::named(&name, &[]),
                        relation: Relation::Conforms,
                        right: self.framework_type(protocol, Some(place))?,
                    });
                } else if self.witnessed(bound) {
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
        for (position, bound) in trait_item.generics.bounds.iter().enumerate() {
            if position == own {
                continue;
            }
            value.extend(self.atomic_requirements(bound, place)?);
            if let Some(protocol) = self.direct_protocol(bound.trait_id) {
                value.push(Requirement {
                    left: self.swift_type(&bound.self_ty, Some(place))?,
                    relation: Relation::Conforms,
                    right: self.framework_type(protocol, Some(place))?,
                });
            } else if self.witnessed(bound) {
                let member = bound_member(position);
                names.push(member.clone());
                types.push(self.bound_declaration(
                    member,
                    bound,
                    &trait_item.generics.projections,
                    place,
                )?);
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
    fn bound_declaration(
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

    /// The requirement of the protocol of `trait_item` `method` is: generic at the method's own
    /// type parameters and the witnesses of its bounds, numbered after the trait's as a default
    /// method numbers them, then handed the drop of each of its own type parameters whose values
    /// it may drop, so an impl's method and the default both meet it.
    pub(super) fn requirement(
        &self,
        method: &'ir TraitMethod,
        trait_item: &'ir Trait,
    ) -> Option<Declaration> {
        let parent = &trait_item.generics;
        let mut functions = erased(parent, ErasedOf::Parent);
        functions.extend(erased(&method.generics, ErasedOf::Function));
        let previous = self.erased.replace(functions);
        let bounds = parent
            .bounds
            .iter()
            .chain(&method.generics.bounds)
            .cloned()
            .enumerate()
            .collect();
        let outer = self.bounds.replace(bounds);
        let declared = self.declared_requirement(method, trait_item);
        self.erased.replace(previous);
        self.bounds.replace(outer);
        declared
    }

    fn declared_requirement(
        &self,
        method: &'ir TraitMethod,
        trait_item: &'ir Trait,
    ) -> Option<Declaration> {
        let parent = &trait_item.generics;
        let span = self.symbol_span(method.symbol);
        let Some(place) = span else {
            self.error_unplaced("rydshift: a method of a trait with no place in the source");
            return None;
        };
        let mut witnesses = self.type_parameters(&method.generics);
        self.bound_witnesses(&method.generics, parent.bounds.len(), place, &mut witnesses)?;
        let dropped = self.method_dropped(trait_item, &method.generics);
        for param in &dropped {
            witnesses.add_drop_glue(&param.id);
        }
        let Some(name) = self.symbol_name(method.symbol) else {
            self.error_unplaced("rydshift: a method the symbol table does not name");
            return None;
        };
        let mut params = Vec::new();
        for (position, ty) in method.params.iter().enumerate() {
            let passed = requirement_place(method, position);
            params.push(Param {
                escaping: true,
                label: None,
                name: format!("param{position}"),
                ty: match passed {
                    Some(pointee) => self.swift_inout_type(pointee, span)?,
                    None => self.swift_type(ty, span)?,
                },
                inout: passed.is_some(),
            });
        }
        params.extend(witnesses.params);
        // What each call hands the impl that meets the method, for the types its own type
        // parameters build that it sorts by.
        let (required_generics, required) =
            Self::required_params(&self.required_layouts(method.symbol));
        witnesses.generics.extend(required_generics);
        params.extend(required);
        // The value of each of the method's own const parameters, which each call hands.
        for param in &method.generics.params {
            if let GenericParamKind::Const(ty) = &param.kind {
                params.push(Param {
                    escaping: true,
                    label: None,
                    name: parameter(&param.id),
                    ty: self.swift_type(ty, span)?,
                    inout: false,
                });
            }
        }
        for param in dropped {
            params.push(Param {
                escaping: true,
                label: None,
                name: drop_glue_value_name(&param.id),
                ty: SwiftType::Metatype(Box::new(drop_glue_parameter(&param.id))),
                inout: false,
            });
        }
        if method.caller.handed() {
            params.push(Param {
                escaping: true,
                label: None,
                name: CALLER.to_owned(),
                ty: Runtime::Location.ty(Vec::new()),
                inout: false,
            });
        }
        Some(Declaration::Function(SwiftFunction {
            name,
            is_static: true,
            generics: witnesses.generics,
            params,
            throws: Some(panics()),
            output: self.swift_type(&method.output, span)?,
            requirements: witnesses.requirements,
            body: None,
        }))
    }
}
