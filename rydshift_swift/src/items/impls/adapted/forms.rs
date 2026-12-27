//! How a trait's requirement holds what an impl's method takes and gives, where the method holds it
//! otherwise: a `&mut` of a type parameter or an associated type as a `MutRef`, which the method
//! takes as the object or the window the impl's type makes of it, and a value of an associated
//! type generic over parameters of its own as `Any`.

use rydshift_ir::generics::{GenericParam, GenericParamKind};
use rydshift_ir::item::{Function, Param as DeclaredParam, Trait, TraitMethod};
use rydshift_ir::types::Type;

use super::{AtImpl, param_ids};
use crate::SwiftCodegen;
use crate::body::addressed_references::signatures::{Slot, names_parameter};
use crate::generics::crossed::Instantiation;
use crate::generics::crossed::instantiation::projections;
use crate::items::inout::requirement_place;
use crate::items::projected::matched;
use crate::runtime::Runtime;
use crate::swift::{Declaration, Function as SwiftFunction, Param, Type as SwiftType};
use crate::types::{mutable_reference_is_object, parameter};

/// The types a requirement takes and gives, of the impl's types and the method's own parameters.
pub(in crate::items::impls) struct Forms {
    pub(super) params: Vec<SwiftType>,
    pub(super) output: SwiftType,
    /// Each type parameter of the method's own, beside the requirement's in its place.
    pub(super) generics: Vec<(String, String)>,
}

impl Forms {
    /// The forms with each generic parameter `names` names named as it says.
    pub(super) fn renamed(&self, names: &[(String, String)]) -> (Vec<SwiftType>, SwiftType) {
        (
            self.params.iter().map(|ty| ty.renamed(names)).collect(),
            self.output.renamed(names),
        )
    }
}

impl SwiftCodegen<'_> {
    /// The forms `method` of `trait_item`, the requirement `function` meets, holds what it takes
    /// and gives in: generic code's, as a call of it at the impl crosses them. `taken` is what
    /// `function` takes.
    pub(super) fn required_forms(
        &self,
        at_impl: &AtImpl<'_>,
        (trait_item, method): (&Trait, &TraitMethod),
        (function, taken): (&Function, &[DeclaredParam]),
    ) -> Option<Forms> {
        let Some(span) = self.symbol_span(function.symbol) else {
            self.error_unplaced("rydshift: a method of an impl with no place in the source");
            return None;
        };
        let params: Vec<GenericParam> = trait_item
            .generics
            .params
            .iter()
            .chain(&method.generics.params)
            .cloned()
            .collect();
        let arguments = params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| at_impl.ty(&Type::Parameter(param.id.clone())))
            .collect();
        let mut instantiation = Instantiation::plain(params, arguments, Vec::new());
        let mut normalized = Vec::new();
        let declared = method.params.iter().chain(std::iter::once(&method.output));
        let own = taken
            .iter()
            .map(|param| &param.ty)
            .chain(std::iter::once(&function.output));
        for (declared, own) in declared.zip(own) {
            // What the impl gives may name associated types of its own types, which the method is
            // written with the values of.
            let given = at_impl.ty(declared);
            let open = projections(&given);
            let mut known = vec![None; open.len()];
            matched(&given, own, &open, &mut known);
            for projection in projections(&instantiation.instantiated(declared)) {
                let given = at_impl.ty(&projection).replaced(&|part| {
                    let position = open.iter().position(|projection| projection == part)?;
                    known.get(position).cloned().flatten()
                });
                normalized.push((projection, given));
            }
        }
        instantiation.normalized = normalized;
        let mut params = Vec::new();
        for (position, declared) in method.params.iter().enumerate() {
            // A shared slice it declares as a reference to a type parameter whose place it keeps
            // is the `MutRef` of the window, as the requirement takes it.
            if let Some(param) = taken.get(position)
                && let Type::Reference { pointee, .. } = &param.ty
                && self.takes_generic_slice(function, Slot::Parameter(position), &param.ty)
            {
                params.push(Runtime::MutRef.ty(vec![self.swift_type(pointee, Some(span))?]));
                continue;
            }
            // So is the place of an object the requirement keeps, which the method takes as itself.
            if let Some(param) = taken.get(position)
                && let Type::Reference {
                    mutable: false,
                    pointee,
                } = &param.ty
                && names_parameter(declared)
                && self.held_reference(declared)
                && mutable_reference_is_object(pointee)
            {
                params.push(Runtime::MutRef.ty(vec![self.swift_type(pointee, Some(span))?]));
                continue;
            }
            params.push(match requirement_place(method, position) {
                Some(Type::Slice(element)) => {
                    Runtime::MutSlice.ty(vec![self.callee_type(element, &instantiation, span)?])
                }
                Some(pointee) => self.callee_type(pointee, &instantiation, span)?,
                None => self.callee_type(declared, &instantiation, span)?,
            });
        }
        Some(Forms {
            params,
            output: self.callee_type(&method.output, &instantiation, span)?,
            generics: at_impl
                .own_params
                .iter()
                .zip(param_ids(&method.generics.params))
                .map(|(own, required)| (parameter(&own.id), parameter(required)))
                .collect(),
        })
    }
}

/// `function` with each of its own generic parameters named as `names` says.
pub(super) fn generics_renamed(
    function: &SwiftFunction,
    names: &[(String, String)],
) -> SwiftFunction {
    let mut renamed = function.clone();
    for generic in &mut renamed.generics {
        if let Some((_, name)) = names.iter().find(|(from, _)| *from == generic.name) {
            generic.name.clone_from(name);
        }
        generic.conforms = generic.conforms.as_ref().map(|kind| kind.renamed(names));
    }
    for clause in &mut renamed.requirements {
        clause.left = clause.left.renamed(names);
        clause.right = clause.right.renamed(names);
    }
    if let Some(throws) = &mut renamed.throws {
        throws.ty = throws.ty.renamed(names);
    }
    types_renamed(renamed, names)
}

/// `function` with each generic parameter `names` names written so in what it takes and gives.
pub(super) fn types_renamed(
    mut function: SwiftFunction,
    names: &[(String, String)],
) -> SwiftFunction {
    function.params = function
        .params
        .into_iter()
        .map(|param| Param {
            ty: param.ty.renamed(names),
            ..param
        })
        .collect();
    function.output = function.output.renamed(names);
    function
}

/// `declaration`, a requirement, with its generics named as `names` says.
pub(super) fn requirement_renamed(
    declaration: Declaration,
    names: &[(String, String)],
) -> Declaration {
    if let Declaration::Function(function) = &declaration {
        Declaration::Function(generics_renamed(function, names))
    } else {
        declaration
    }
}
