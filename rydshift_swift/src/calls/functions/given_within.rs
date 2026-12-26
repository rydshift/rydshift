//! What a call gives that holds values of the callee's type parameters inside another type, by
//! value or behind a reference, where an impl of the crate's for every `Cow` pins one of them:
//! generic code holds each such `Cow` as that impl's witness does, and the call makes the whole the
//! caller's, part by part (`items::recast`), a struct or an enum of the crate's by a function of
//! its own (`forwarded::adts::local`).

use rydshift_ir::body::OperandRow;
use rydshift_ir::call::Proof;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::kept_cows::cow_parts;
use crate::body::Lowering;
use crate::items::traits::erased_associated::forwarded::adts::local::Laying;
use crate::swift::{Expression as SwiftExpression, Type as SwiftType};
use crate::types::parameter;

/// Each type parameter `declared` names, with what `actual`, the same type at a call, has it at:
/// behind a reference too, whose place `recast` reads and writes as the other's.
pub(super) fn parameters_at<'ty>(
    (declared, actual): (&'ty Type, &'ty Type),
    found: &mut Vec<(&'ty Type, &'ty Type)>,
) {
    if let Type::Parameter(_) = declared {
        found.push((declared, actual));
    } else if let (Type::Tuple(declared_parts), Type::Tuple(actual_parts))
    | (Type::Std(_, declared_parts), Type::Std(_, actual_parts))
    | (Type::Adt(_, declared_parts, _), Type::Adt(_, actual_parts, _)) =
        (declared, actual)
    {
        for parts in declared_parts.iter().zip(actual_parts.iter()) {
            parameters_at(parts, found);
        }
    } else if let (
        Type::Array {
            element: declared, ..
        },
        Type::Array {
            element: actual, ..
        },
    ) = (declared, actual)
    {
        parameters_at((&**declared, &**actual), found);
    } else if let (Type::Slice(declared), Type::Slice(actual))
    | (
        Type::Reference {
            pointee: declared, ..
        },
        Type::Reference {
            pointee: actual, ..
        },
    )
    | (
        Type::RawPointer {
            pointee: declared, ..
        },
        Type::RawPointer {
            pointee: actual, ..
        },
    ) = (declared, actual)
    {
        parameters_at((&**declared, &**actual), found);
    } else if let (
        Type::Function {
            params: declared_params,
            output: declared_output,
            ..
        },
        Type::Function {
            params: actual_params,
            output: actual_output,
            ..
        },
    ) = (declared, actual)
    {
        // A function is recast through what it takes and gives.
        for parts in declared_params.iter().zip(actual_params.iter()) {
            parameters_at(parts, found);
        }
        parameters_at((&**declared_output, &**actual_output), found);
    } else if let (Type::TraitObject(declared), Type::TraitObject(actual)) = (declared, actual) {
        let bound = |object: &'ty TraitObject| {
            let fixed = object.associated.iter().map(|binding| &binding.ty);
            object.types().chain(fixed).collect::<Vec<_>>()
        };
        for parts in bound(declared).into_iter().zip(bound(actual)) {
            parameters_at(parts, found);
        }
    }
}

impl Lowering<'_, '_> {
    /// `called`, what a call gives as `output` of what declares it `declared`, which holds a value
    /// of one of the callee's type parameters inside another type at a `Cow` whose bound one of
    /// `proofs` proves by an impl of the crate's for every `Cow`: what generic code gives, each
    /// such `Cow` the impl's, made the caller's.
    pub(super) fn given_within_cows(
        &self,
        called: SwiftExpression,
        (declared, proofs): (&Type, &[Proof]),
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        // A value of the parameter itself is `given_witnessed_cow`'s.
        if matches!(declared, Type::Parameter(_)) {
            return Some(called);
        }
        let mut found = Vec::new();
        parameters_at((declared, output), &mut found);
        let mut pinned: Vec<(String, SwiftType)> = Vec::new();
        // What the caller lends the methods of an object it is given holds the same `Cow`s.
        let mut laid: Vec<(SwiftType, Laying)> = Vec::new();
        for (generic, instantiated) in &found {
            let Type::Parameter(id) = generic else {
                continue;
            };
            let name = parameter(id);
            let witnessed = self
                .witnessed_cow_param(proofs, (*generic, *instantiated))
                .zip(cow_parts(instantiated));
            let Some((param, parts)) = witnessed else {
                continue;
            };
            if !pinned.iter().any(|(known, _)| *known == name) {
                pinned.push((name, self.witnessed_cow_form(&param, parts, span)?));
                let (borrowed, _) = parts;
                if self.keeps_cow_param(&param)
                    && let Some(laying) = self.laying(borrowed, (span, OperandRow::OUTPUT))
                {
                    laid.push(laying);
                }
            }
        }
        if pinned.is_empty() {
            return Some(called);
        }
        // Every other parameter is what the call has it at.
        let at_call = declared.with_parameters(&|id| {
            let name = parameter(id);
            if pinned.iter().any(|(known, _)| *known == name) {
                return None;
            }
            found.iter().find_map(|(generic, instantiated)| {
                matches!(generic, Type::Parameter(other) if other == id)
                    .then(|| (*instantiated).clone())
            })
        });
        let held = self.ty(&at_call, span)?.substituted(&pinned);
        let own = self.ty(output, span)?;
        self.recast_laid_cow(called, (&held, &own), laid, span)
    }
}
