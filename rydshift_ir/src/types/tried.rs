//! The types the standard library implements `Try` for, and the outputs and errors they hold.

use super::{AssociatedTypeId, StdAssociatedType, Type, Tys};
use crate::call::TraitId;
use crate::generics::TraitRef;
use crate::std_item::{StdTrait, StdType};

/// The shape of a type of the families the standard library implements `Try`, `FromResidual`
/// and `Residual` for.
pub enum Family<'ty> {
    /// `Option<T>`.
    Option(&'ty Type),
    /// `Result<T, E>`, or `ControlFlow<E, T>`, held alike.
    Result(&'ty Type, &'ty Type),
    /// `Poll<Result<T, E>>`.
    PollResult(&'ty Type, &'ty Type),
    /// `Poll<Option<Result<T, E>>>`.
    PollOptionResult(&'ty Type, &'ty Type),
}

/// The output and error of a result's type arguments.
fn pair(arguments: &[Type]) -> Option<(&Type, &Type)> {
    match arguments {
        [output, error] => Some((output, error)),
        [] | [_] | [_, _, _, ..] => None,
    }
}

/// Which of the families `ty` is of, where it is of one.
pub fn family(ty: &Type) -> Option<Family<'_>> {
    let Type::Std(std_type, arguments) = ty else {
        return None;
    };
    if *std_type == StdType::Option {
        return arguments.first().map(Family::Option);
    }
    if matches!(std_type, StdType::Result | StdType::ControlFlow) {
        return pair(arguments).map(|(output, error)| Family::Result(output, error));
    }
    if *std_type != StdType::Poll {
        return None;
    }
    let polled = arguments.first()?;
    if let Type::Std(StdType::Result, held) = polled {
        return pair(held).map(|(output, error)| Family::PollResult(output, error));
    }
    if let Type::Std(StdType::Option, held) = polled
        && let Some(Type::Std(StdType::Result, held)) = held.first()
    {
        return pair(held).map(|(output, error)| Family::PollOptionResult(output, error));
    }
    None
}

/// What the standard library's impls give `associated` of `trait_ref` where its self type is of
/// one of their families: `Try::Output` and `Try::Residual`, and `Residual::TryType` of a residual
/// (`Option<!>`, `Result<!, E>`, `ControlFlow<B, !>`). A `ControlFlow` is held as `[C, B]`.
pub fn standard_projection(trait_ref: &TraitRef, associated: &AssociatedTypeId) -> Option<Type> {
    let AssociatedTypeId::Std(associated) = associated else {
        return None;
    };
    let Type::Std(std_type, held) = &trait_ref.self_ty else {
        return None;
    };
    let residual =
        |error: &Type| Type::Std(StdType::Result, Tys::new(vec![Type::Never, error.clone()]));
    match (trait_ref.trait_id, associated) {
        (TraitId::Std(StdTrait::Try), StdAssociatedType::Output) => {
            Some(match family(&trait_ref.self_ty)? {
                Family::Option(output) | Family::Result(output, _) => output.clone(),
                Family::PollResult(output, _) => {
                    Type::Std(StdType::Poll, Tys::new(vec![output.clone()]))
                }
                Family::PollOptionResult(output, _) => Type::Std(
                    StdType::Poll,
                    Tys::new(vec![Type::Std(
                        StdType::Option,
                        Tys::new(vec![output.clone()]),
                    )]),
                ),
            })
        }
        (TraitId::Std(StdTrait::Try), StdAssociatedType::Residual) => {
            Some(match family(&trait_ref.self_ty)? {
                Family::Option(_) => Type::Std(StdType::Option, Tys::new(vec![Type::Never])),
                Family::Result(_, error) => {
                    Type::Std(*std_type, Tys::new(vec![Type::Never, error.clone()]))
                }
                Family::PollResult(_, error) | Family::PollOptionResult(_, error) => {
                    residual(error)
                }
            })
        }
        (TraitId::Std(StdTrait::Residual), StdAssociatedType::TryType) => {
            let output = trait_ref.types().next()?.clone();
            if *std_type == StdType::Option {
                return Some(Type::Std(StdType::Option, Tys::new(vec![output])));
            }
            if matches!(std_type, StdType::Result | StdType::ControlFlow) {
                return Some(Type::Std(
                    *std_type,
                    Tys::new(vec![output, held.get(1)?.clone()]),
                ));
            }
            None
        }
        (TraitId::Std(_) | TraitId::User(_), _) => None,
    }
}

/// `ty` with each projection the standard library's impls of `Try` and `Residual` give a type
/// replaced by that type, innermost first.
pub fn standard_projections(ty: &Type) -> Type {
    let mut current = ty.clone();
    loop {
        let replaced = current.replaced(&|part| {
            let Type::Projection {
                trait_ref,
                associated,
            } = part
            else {
                return None;
            };
            standard_projection(trait_ref, associated)
        });
        if replaced == current {
            return current;
        }
        current = replaced;
    }
}
