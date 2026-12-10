//! An impl's own fold or provided consumer of the iterator traits, whose closure the runtime's
//! iterator witnesses hand as they hand their own: `Iterator`'s `fold`, `try_fold`, `for_each`,
//! `try_for_each` and consumers of one closure, and `DoubleEndedIterator`'s `rfold` and `try_rfold`. A call of
//! one hands its closure as the function takes it.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamId, GenericParamKind};
use rydshift_ir::item::{Code, Function};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;
use rydshift_ir::types::folded::{Folded, folded};

use super::Member;
use crate::generics::callables::{Erased, ErasedAs};
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression, Param, Statement, Type as SwiftType};

/// Which fold of the iterator traits a function overrides.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Fold {
    /// `fold` or `rfold`, whose folder gives what it accumulates.
    Plain,
    /// `try_fold`, `try_for_each` or `try_rfold`, whose folder and result are the runtime's flow.
    ShortCircuiting,
    /// A provided consumer of one closure, such as `any` or `reduce`, which the witness hands as a
    /// Swift function.
    Consumer,
}

/// The fold that `name`, a method of an impl of `trait_id`, overrides, where it overrides one.
pub(crate) fn overridden(trait_id: TraitId, name: &str) -> Option<Fold> {
    let TraitId::Std(trait_id) = trait_id else {
        return None;
    };
    let (folds, fold) = match name {
        "fold" => (StdTrait::Iterator, Fold::Plain),
        "try_fold" | "try_for_each" | "try_find" | "try_reduce" => {
            (StdTrait::Iterator, Fold::ShortCircuiting)
        }
        "for_each" => (StdTrait::Iterator, Fold::Plain),
        "any" | "all" | "find" | "position" | "find_map" | "reduce" | "max_by" | "min_by" => {
            (StdTrait::Iterator, Fold::Consumer)
        }
        "rfold" => (StdTrait::DoubleEndedIterator, Fold::Plain),
        "try_rfold" => (StdTrait::DoubleEndedIterator, Fold::ShortCircuiting),
        _ => return None,
    };
    (trait_id == folds).then_some(fold)
}

/// Fits `erased`, the closures a function that overrides `fold` takes, to its folder, which
/// reports no location, and is a Swift function where the fold short-circuits or consumes.
pub(crate) fn fit_folders(fold: Fold, erased: &mut [Erased]) {
    for closure in erased.iter_mut() {
        closure.located = false;
        match fold {
            Fold::Plain => {}
            Fold::ShortCircuiting | Fold::Consumer => closure.held = ErasedAs::Function,
        }
    }
}

/// Fits `erased`, the closures `function` takes, to the folder of the fold it overrides, which
/// reports no location, and gives the result parameter and accumulated type of a
/// short-circuiting one, whose result the runtime's flow is.
pub(super) fn fitted_fold(
    member: &Member<'_>,
    name: Option<&str>,
    function: &Function,
    erased: &mut [Erased],
) -> Option<(GenericParamId, Type)> {
    let Member::TraitImpl { trait_id, .. } = member else {
        return None;
    };
    let name = name?;
    let fold = overridden(*trait_id, name)?;
    fit_folders(fold, erased);
    match fold {
        Fold::Plain | Fold::Consumer => None,
        // `try_find` and `try_reduce` give what their default makes of their closure's result:
        // the closure's flow goes on with whether an item is found, or with the items reduced.
        Fold::ShortCircuiting if matches!(name, "try_find" | "try_reduce") => {
            let result = function
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
                .find(|param| erased.iter().all(|closure| closure.param != param.id))?;
            let accumulated = if name == "try_find" {
                Type::Bool
            } else {
                let Some(Folded::Flow(Type::Std(StdType::Option, items))) =
                    folded(&function.output, &result.id)
                else {
                    return None;
                };
                items.first()?.clone()
            };
            Some((result.id.clone(), accumulated))
        }
        Fold::ShortCircuiting => match (&function.output, &function.code) {
            // `try_for_each` folds nothing.
            (Type::Parameter(result), Code::Body { .. } | Code::Declared { .. })
                if name == "try_for_each" =>
            {
                Some((result.clone(), Type::Unit))
            }
            (
                Type::Parameter(result),
                Code::Body { params, .. } | Code::Declared { params, .. },
            ) => params
                .get(1)
                .map(|initial| (result.clone(), initial.ty.clone())),
            (
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Projection { .. }
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Std(_, _),
                _,
            )
            | (_, Code::Island(_)) => None,
        },
    }
}

/// `body`, of a function that overrides a fold, run where each function it takes, which the
/// runtime's requirement takes for the call alone, may be held as an `Owning` the body hands on:
/// what the fold is handed it never keeps past the call.
pub(crate) fn unescaped(
    params: &[Param],
    body: Vec<Statement>,
    output: &SwiftType,
) -> Vec<Statement> {
    params
        .iter()
        .filter(|param| !param.escaping && matches!(param.ty, SwiftType::Function { .. }))
        .fold(body, |body, param| {
            let held = Expression::name("withoutActuallyEscaping").call_with(vec![
                Argument::unlabelled(Expression::name(&param.name)),
                Argument {
                    label: Some("do".to_owned()),
                    value: Expression::Closure {
                        params: vec![(param.name.clone(), param.ty.clone())],
                        throws: Some(panics()),
                        output: output.clone(),
                        body,
                    },
                },
            ]);
            vec![Statement::Return(Some(held.tried()))]
        })
}
