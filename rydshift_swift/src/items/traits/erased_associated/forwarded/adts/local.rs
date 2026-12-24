//! What a call gives back, or is handed, holding values generic code holds otherwise, made the
//! other side's by the function of each struct or enum of the crate's it holds, and the recaster of
//! each that holds an object whose trait's methods have bounds of their own: members of the
//! module's namespace, declared once for every call in the module that meets the type. One met
//! again inside itself, at any arguments, calls its own function, generic at what each parameter
//! is on either side. What a call hands places each borrow its caller holds by value where it
//! lies, as the caller's code does (`Laying`).

use std::cell::RefCell;

use rydshift_ir::symbol::SpanId;

use super::{Adts, RecastFunction, no_leaf};
use crate::SwiftCodegen;
use crate::items::recast::{Crossing, recast_crossing, runtime_arguments};
use crate::runtime::Runtime;
use crate::swift::{Declaration, Expression, Type as SwiftType};

/// The functions and recasters the module's calls have declared so far, by the type's path.
#[derive(Default)]
pub(crate) struct GivenRecasts {
    declared: Vec<(Vec<String>, RecastFunction)>,
    recasters: Vec<Vec<String>>,
    functions: Vec<Declaration>,
}

impl GivenRecasts {
    /// What the module declares of them.
    pub(crate) fn declarations(self) -> Vec<Declaration> {
        self.functions
    }
}

/// How a borrow the caller holds by value is made the `MutRef` generic code holds of where it
/// lies: a slice laid out in rows of the expression's, and text at the place its storage says.
#[derive(Clone)]
pub(crate) enum Laying {
    Row(Expression),
    Text,
}

/// `value`, a borrow of `from` the caller holds by value, as `to`, the `MutRef` of where it lies,
/// by how `laid` places one of `from`: none where it places none.
pub(super) fn laid_lent(
    laid: &[(SwiftType, Laying)],
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
) -> Option<Expression> {
    runtime_arguments(to, Runtime::MutRef)?;
    let (_, laying) = laid.iter().find(|(known, _)| known == from)?;
    Some(match laying {
        Laying::Row(row) => value
            .member("laidOut")
            .call(vec![row.clone()])
            .member("genericPlace"),
        Laying::Text => Runtime::RawPointers
            .value()
            .member("placedText")
            .call(vec![value]),
    })
}

/// `value`, of `from`, as `to`, the caller's of what the call at `place` gives: none where a part
/// has no conversion, in which case the module declares nothing of it.
pub(crate) fn recast_at_call(
    codegen: &SwiftCodegen<'_>,
    place: SpanId,
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
) -> Option<Expression> {
    recast_handed(
        codegen,
        place,
        value,
        (from, to),
        (Crossing::Moved, Vec::new()),
    )
}

/// `value`, of `from`, as `to`, crossing as `crossing`: what the call at `place` hands generic
/// code made as it holds it, each borrow of a type `laid` names placed as it says, or what it gives
/// made the caller's. None where a part has no conversion, the module declaring nothing of it.
pub(crate) fn recast_handed(
    codegen: &SwiftCodegen<'_>,
    place: SpanId,
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
    (crossing, laid): (Crossing, Vec<(SwiftType, Laying)>),
) -> Option<Expression> {
    let known = codegen.given_recasts.take();
    let lengths = (
        known.declared.len(),
        known.recasters.len(),
        known.functions.len(),
    );
    let adts = Adts {
        codegen,
        prefix: "given".to_owned(),
        place,
        through: Vec::new(),
        declared: RefCell::new(known.declared),
        recasters: RefCell::new(known.recasters),
        functions: RefCell::new(known.functions),
        laid,
    };
    let made = recast_crossing(value, (from, to), &no_leaf, &adts, crossing);
    let mut declared = adts.declared.take();
    let mut recasters = adts.recasters.take();
    let mut functions = adts.functions.take();
    // A conversion that fails declares none of what it began, which a later call would name.
    if made.is_none() {
        declared.truncate(lengths.0);
        recasters.truncate(lengths.1);
        functions.truncate(lengths.2);
    }
    codegen.given_recasts.replace(GivenRecasts {
        declared,
        recasters,
        functions,
    });
    made
}
