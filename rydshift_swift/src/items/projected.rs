//! A type of the crate's whose fields name projections of its parameters is generic at each, as
//! `_Projected<index>` (`Adt::projections`): within its declaration each projection is that
//! parameter, and a `Type::Adt` names it at the projections' arguments after its own. A trait
//! impl's witness is generic in turn at each projection its self type holds that its bounds do
//! not prove, which a proof reads from the self type it proves the trait of.

use std::cell::RefCell;

use rydshift_ir::adt::Adt;
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::swift::Type as SwiftType;

/// The type parameter of a type's declaration that is its projection at `index`.
pub(crate) fn projected_parameter(index: usize) -> String {
    format!("_Projected{index}")
}

/// The type parameter of a witness that is the glue of its projection at `index`.
pub(crate) fn projected_drop_parameter(index: usize) -> String {
    format!("_DropProjected{index}")
}

/// The type parameters of `adt`'s declaration for its projections.
pub(crate) fn projected_parameters(adt: &Adt) -> impl Iterator<Item = String> {
    (0..adt.projections.len()).map(projected_parameter)
}

impl SwiftCodegen<'_> {
    /// The type arguments of a `Type::Adt` of the crate's type `symbol`, without its projections'.
    pub(crate) fn type_arguments<'arguments>(
        &self,
        symbol: SymbolId,
        arguments: &'arguments [Type],
    ) -> &'arguments [Type] {
        match self.context.index.adt(symbol) {
            Some(adt) => arguments
                .get(..adt.type_argument_count())
                .unwrap_or(arguments),
            None => arguments,
        }
    }

    /// What `run` makes, with each of `projections`, a type's in order, held as its declaration's
    /// parameter.
    pub(crate) fn holding_projections<T>(
        &self,
        projections: &[Type],
        run: impl FnOnce() -> T,
    ) -> T {
        let held = projections
            .iter()
            .enumerate()
            .map(|(index, projection)| {
                (
                    projection.clone(),
                    SwiftType::Named {
                        path: vec![projected_parameter(index)],
                        arguments: Vec::new(),
                    },
                )
            })
            .collect();
        let outer = self.held_projections.replace(held);
        let made = run();
        self.held_projections.replace(outer);
        made
    }

    /// The parameter `projection` is held as, where the code being generated holds it as one.
    pub(crate) fn held_projection(&self, projection: &Type) -> Option<SwiftType> {
        self.held_projections
            .borrow()
            .iter()
            .find(|(held, _)| held == projection)
            .map(|(_, parameter)| parameter.clone())
    }
}

/// Whether `ty` names any of `wanted`.
fn names_any(ty: &Type, wanted: &[Type]) -> bool {
    let named = RefCell::new(false);
    ty.replaced(&|part| {
        if wanted.contains(part) {
            named.replace(true);
            return Some(part.clone());
        }
        None
    });
    named.into_inner()
}

/// Sets in `found` what each of `wanted`, projections `declared` names, is in `instantiated`,
/// the same type as a use of it names it. False where the two part ways around one of them.
fn matched(
    declared: &Type,
    instantiated: &Type,
    wanted: &[Type],
    found: &mut [Option<Type>],
) -> bool {
    if let Some(position) = wanted.iter().position(|projection| projection == declared) {
        if let Some(slot) = found.get_mut(position) {
            *slot = Some(instantiated.clone());
        }
        return true;
    }
    let each = |declared: &[Type], instantiated: &[Type], found: &mut [Option<Type>]| {
        declared.len() == instantiated.len()
            && declared
                .iter()
                .zip(instantiated)
                .all(|(declared, instantiated)| matched(declared, instantiated, wanted, found))
    };
    let parted = match (declared, instantiated) {
        (
            Type::Reference {
                mutable: declared_mutable,
                pointee: declared,
            },
            Type::Reference {
                mutable: instantiated_mutable,
                pointee: instantiated,
            },
        ) if declared_mutable == instantiated_mutable => {
            return matched(declared, instantiated, wanted, found);
        }
        (
            Type::Array {
                element: declared, ..
            },
            Type::Array {
                element: instantiated,
                ..
            },
        )
        | (Type::Slice(declared), Type::Slice(instantiated)) => {
            return matched(declared, instantiated, wanted, found);
        }
        (Type::Tuple(declared), Type::Tuple(instantiated)) => {
            return each(declared, instantiated, found);
        }
        (
            Type::Adt(declared_symbol, declared, _),
            Type::Adt(instantiated_symbol, instantiated, _),
        ) if declared_symbol == instantiated_symbol => {
            return each(declared, instantiated, found);
        }
        (Type::Std(declared_type, declared), Type::Std(instantiated_type, instantiated))
            if declared_type == instantiated_type =>
        {
            return each(declared, instantiated, found);
        }
        (
            Type::Function {
                params: declared_params,
                output: declared_output,
                ..
            },
            Type::Function {
                params: instantiated_params,
                output: instantiated_output,
                ..
            },
        ) => {
            return each(declared_params, instantiated_params, found)
                && matched(declared_output, instantiated_output, wanted, found);
        }
        _ => true,
    };
    // Parts that differ in shape are matched only where they hold none of what is wanted.
    parted && !names_any(declared, wanted)
}

impl SwiftCodegen<'_> {
    /// The projections `implementation`'s self type holds that its bounds do not prove, which its
    /// witness is generic at, in the order the self type names them.
    pub(crate) fn witness_projections(&self, implementation: &Impl) -> Vec<Type> {
        let found = RefCell::new(Vec::new());
        implementation.self_ty.replaced(&|part| {
            let Type::Projection { .. } = part else {
                return None;
            };
            let mut found = found.borrow_mut();
            if !found.contains(part) {
                found.push(part.clone());
            }
            Some(part.clone())
        });
        let bounds = self.bounds.replace(
            implementation
                .generics
                .bounds
                .iter()
                .cloned()
                .enumerate()
                .collect(),
        );
        let mut unproven = found.into_inner();
        unproven.retain(|projection| self.proven_projection_type(projection).is_none());
        self.bounds.replace(bounds);
        unproven
    }

    /// What `implementation`'s witness is handed for its projections, read from `self_type`, the
    /// type a proof proves the trait of: each projection, then the glue of each.
    pub(crate) fn witness_projection_arguments(
        &self,
        implementation: &Impl,
        self_type: Option<&Type>,
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let projections = self.witness_projections(implementation);
        if projections.is_empty() {
            return Some(Vec::new());
        }
        let Some(self_type) = self_type else {
            return self.unsupported(
                Some(span),
                "a direct call of a method of an impl whose type holds a projection its bounds do not prove",
            );
        };
        let mut found = vec![None; projections.len()];
        if !matched(&implementation.self_ty, self_type, &projections, &mut found) {
            self.error(
                span,
                "rydshift: a proof of a trait of a type other than its impl's",
            );
            return None;
        }
        let Some(values) = found.into_iter().collect::<Option<Vec<Type>>>() else {
            self.error(
                span,
                "rydshift: a proof of a trait of a type other than its impl's",
            );
            return None;
        };
        let mut arguments = Vec::new();
        for value in &values {
            arguments.push(self.swift_type(value, Some(span))?);
        }
        for value in &values {
            arguments.push(self.drop_glue_type(value, span)?);
        }
        Some(arguments)
    }
}
