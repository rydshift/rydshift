//! What the back end changes in the IR before it generates. A value marked with where a standard
//! function's own integers are crosses only at those the program holds otherwise than the runtime
//! (`IntegerHolding::crosses`), and is the value itself where it has none.

use rydshift_ir::call::StdTraitMethodName;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::crossing::{Crossing, StdCallee};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdItem;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::std_item::num::{NumFunction, Numeric};
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::walk::module_expressions;
use rydshift_ir::{Crate, Module};

use crate::decisions::IntegerHolding;

/// Lowers every module of `krate`, its own and those it links, for a program that holds its
/// integers as `holding`.
pub(crate) fn lower(krate: &mut Crate, holding: IntegerHolding) {
    let linked = krate
        .linked
        .iter_mut()
        .flat_map(|linked| &mut linked.modules);
    for module in krate.modules.iter_mut().chain(linked) {
        lower_module(module, holding);
    }
}

fn lower_module(module: &mut Module, holding: IntegerHolding) {
    module_expressions(module, &mut |expression| {
        lower_crossing(expression, holding)
    });
}

fn lower_crossing(expression: &mut Expression, holding: IntegerHolding) {
    let ExpressionKind::IntegerCrossing {
        value,
        sites,
        crossing,
        callee,
    } = &mut expression.kind
    else {
        return;
    };
    sites.retain(|site| holding.crosses(site.int));
    // A range of bounds a record gives is the runtime's range of numbers once the back end
    // makes it one.
    let of_bounds = *crossing == Crossing::IntoRuntime
        && matches!(
            value.kind,
            ExpressionKind::Coerce {
                kind: CoercionKind::RangeBounds { .. },
                ..
            }
        );
    if !(sites.is_empty() || of_bounds || takes_as_held(*callee)) {
        return;
    }
    let kind = std::mem::replace(&mut expression.kind, ExpressionKind::Tuple(Vec::new()));
    if let ExpressionKind::IntegerCrossing { value, .. } = kind {
        *expression = *value;
    }
}

/// Whether `callee` takes and gives every integer as the program holds it: an integer's own
/// functions and the conversions between integers are the namespace of each type. A float's are
/// the runtime's, and `to_bits` gives a `u64` the runtime holds. Room asked of a vector, a deque
/// or a heap is checked exactly against what can be laid out, however large the count.
fn takes_as_held(callee: StdCallee) -> bool {
    if let StdCallee::Item(StdItem::Vec(function)) = callee {
        return matches!(
            function,
            VecFunction::WithCapacity | VecFunction::Reserve | VecFunction::ReserveExact
        );
    }
    if let StdCallee::Item(StdItem::CollectionMethod(call)) = callee {
        return matches!(
            call.kind,
            CollectionKind::VecDeque | CollectionKind::BinaryHeap
        ) && matches!(
            call.operation,
            CollectionOperation::WithCapacity
                | CollectionOperation::Reserve
                | CollectionOperation::ReserveExact
        );
    }
    match callee {
        StdCallee::Item(StdItem::Atomic(_)) => true,
        StdCallee::Item(StdItem::Num(
            NumFunction::Method(Numeric::Int(_), _)
            | NumFunction::Ascii(_)
            | NumFunction::From
            | NumFunction::TryFrom
            | NumFunction::TryInto,
        )) => true,
        StdCallee::TraitMethod(method) => matches!(
            method.method,
            StdTraitMethodName::From
                | StdTraitMethodName::Into
                | StdTraitMethodName::TryFrom
                | StdTraitMethodName::TryInto
        ),
        StdCallee::Item(_) => false,
    }
}
