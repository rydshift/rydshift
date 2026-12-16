//! What the back end changes in the IR before it generates. A value marked with where a standard
//! function's own integers are crosses only at those the program holds otherwise than the runtime
//! (`IntegerHolding::crosses`), and is the value itself where it has none.

use rydshift_ir::call::std_methods::{StdTraitMethod, StdTraitMethodName};
use rydshift_ir::call::{CallItem, ProofSource, TraitMethodId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::crossing::{Crossing, StdCallee};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::layout::LayoutFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::num::{NumFunction, Numeric};
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::walk::module_expressions;
use rydshift_ir::{Crate, Module};

use crate::decisions::IntegerHolding;

/// Lowers every module of `krate` being generated for a program that holds its integers as
/// `holding`. Linked crates are imported rather than emitted here, so their modules do not need
/// expression lowering.
pub(crate) fn lower(krate: &mut Crate, holding: IntegerHolding) -> Result<(), String> {
    for module in &mut krate.modules {
        lower_module(module, holding);
    }
    Ok(())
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
    // An index the standard library reads by position is read as the program holds it, which
    // reports one past any length exactly.
    let index = matches!(
        callee,
        StdCallee::TraitMethod(StdTraitMethod {
            method: StdTraitMethodName::Index | StdTraitMethodName::IndexMut,
            ..
        }) | StdCallee::Item(StdItem::Ops(OpsFunction::Index | OpsFunction::IndexMut))
    ) && sites.iter().all(|site| site.steps.is_empty());
    if !(sites.is_empty()
        || of_bounds
        || index
        || takes_as_held(*callee)
        || through_program_record(value))
    {
        return;
    }
    let kind = std::mem::replace(&mut expression.kind, ExpressionKind::Tuple(Vec::new()));
    if let ExpressionKind::IntegerCrossing { value, .. } = kind {
        *expression = *value;
    }
}

/// Whether `value` is a call of a standard trait's method through the record of an impl a bound
/// hands in or the crate writes, or through a trait object's vtable: the program's own, which
/// takes and gives every integer as the program holds it.
fn through_program_record(value: &Expression) -> bool {
    let ExpressionKind::Call { call, .. } = &value.kind else {
        return false;
    };
    matches!(
        call.item,
        CallItem::TraitMethod {
            method: TraitMethodId::Std(_),
            ..
        }
    ) && call.proofs.first().is_some_and(|proof| {
        matches!(
            proof.source,
            ProofSource::Local(_)
                | ProofSource::EnclosingBound { .. }
                | ProofSource::AssociatedTypeBound { .. }
                | ProofSource::Vtable { .. }
        )
    })
}

/// Whether `callee` takes and gives every integer as the program holds it: an integer's own
/// functions, a `NonZero`'s and the conversions between integers are the namespace of each type. A float's are
/// the runtime's, and `to_bits` gives a `u64` the runtime holds. Room asked of a vector, a deque
/// or a heap is checked exactly against what can be laid out, however large the count, and so
/// is a `Layout` made of a size. A seek takes and gives positions as the program holds them.
fn takes_as_held(callee: StdCallee) -> bool {
    if let StdCallee::Item(StdItem::Vec(function)) = callee {
        return matches!(
            function,
            VecFunction::WithCapacity
                | VecFunction::Reserve
                | VecFunction::ReserveExact
                | VecFunction::TryReserve
                | VecFunction::TryReserveExact
        );
    }
    // A string's room, which is its bytes', is checked as a vector's is.
    if let StdCallee::Item(StdItem::String(function)) = callee {
        return matches!(
            function,
            StringFunction::Reserve
                | StringFunction::ReserveExact
                | StringFunction::TryReserve
                | StringFunction::TryReserveExact
        );
    }
    if let StdCallee::Item(StdItem::Library(LibraryFunction::StringWithCapacity)) = callee {
        return true;
    }
    // A hash table's room is counted in `usize`, as hashbrown counts it.
    if let StdCallee::Item(StdItem::CollectionMethod(call)) = callee
        && matches!(call.kind, CollectionKind::HashMap | CollectionKind::HashSet)
    {
        return matches!(
            call.operation,
            CollectionOperation::WithCapacity
                | CollectionOperation::WithCapacityAndHasher
                | CollectionOperation::Reserve
                | CollectionOperation::TryReserve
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
                | CollectionOperation::TryReserve
                | CollectionOperation::TryReserveExact
        );
    }
    match callee {
        StdCallee::Item(StdItem::Atomic(_)) => true,
        // A layout's size reaches `isize::MAX`, which the runtime counts exactly.
        StdCallee::Item(StdItem::Layout(LayoutFunction::FromSizeAlign)) => true,
        StdCallee::Item(StdItem::Num(
            NumFunction::Method(Numeric::Int(_), _)
            | NumFunction::NonZero(_)
            | NumFunction::Ascii(_)
            | NumFunction::From
            | NumFunction::TryFrom
            | NumFunction::TryInto,
        )) => true,
        // A seek is called through the record the program holds positions by, as the offsets
        // of its `SeekFrom` are held.
        StdCallee::TraitMethod(method) => matches!(
            method.method,
            StdTraitMethodName::From
                | StdTraitMethodName::Into
                | StdTraitMethodName::TryFrom
                | StdTraitMethodName::TryInto
                | StdTraitMethodName::Seek(_)
        ),
        StdCallee::Item(_) => false,
    }
}
