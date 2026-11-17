//! An impl's own fold of the iterator traits, whose folder the runtime's iterator witnesses hand
//! as they hand their own: `Iterator`'s `fold` and `try_fold`, and `DoubleEndedIterator`'s
//! `rfold` and `try_rfold`. A call of one hands its folder as the function takes it.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::item::{Code, Function};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use super::Member;
use crate::generics::callables::{Erased, ErasedAs};

/// Which fold of the iterator traits a function overrides.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Fold {
    /// `fold` or `rfold`, whose folder gives what it accumulates.
    Plain,
    /// `try_fold` or `try_rfold`, whose folder and result are the runtime's flow.
    ShortCircuiting,
}

/// The fold that `name`, a method of an impl of `trait_id`, overrides, where it overrides one.
pub(crate) fn overridden(trait_id: TraitId, name: &str) -> Option<Fold> {
    let TraitId::Std(trait_id) = trait_id else {
        return None;
    };
    let (folds, fold) = match name {
        "fold" => (StdTrait::Iterator, Fold::Plain),
        "try_fold" => (StdTrait::Iterator, Fold::ShortCircuiting),
        "rfold" => (StdTrait::DoubleEndedIterator, Fold::Plain),
        "try_rfold" => (StdTrait::DoubleEndedIterator, Fold::ShortCircuiting),
        _ => return None,
    };
    (trait_id == folds).then_some(fold)
}

/// Fits `erased`, the closures a function that overrides `fold` takes, to its folder, which
/// reports no location, and is a Swift function where the fold short-circuits.
pub(crate) fn fit_folders(fold: Fold, erased: &mut [Erased]) {
    for closure in erased.iter_mut() {
        closure.located = false;
        if fold == Fold::ShortCircuiting {
            closure.held = ErasedAs::Function;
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
    let fold = overridden(*trait_id, name?)?;
    fit_folders(fold, erased);
    match fold {
        Fold::Plain => None,
        Fold::ShortCircuiting => match (&function.output, &function.code) {
            (Type::Parameter(result), Code::Body { params, .. }) => params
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
