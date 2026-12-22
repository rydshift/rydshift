//! What a derived `Debug` hands the runtime for each field: the value the field's record writes,
//! which the derive reaches through references of its own.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::fmt::FmtFunction;
use rydshift_ir::std_item::item::StdItem;

use super::super::expressions::access::without_copy;

/// `arguments`, those of a call of `item`, with each field a derived `Debug` hands as what its
/// proof among `proofs` writes; and whether each is such a field.
pub(super) fn shown_fields<'ir>(
    item: StdItem,
    proofs: &[Proof],
    arguments: &[&'ir Expression],
) -> Option<Vec<(&'ir Expression, bool)>> {
    // The formatter and the name come first, and a struct's fields each follow their name.
    let field = |position: usize| match item {
        StdItem::Fmt(FmtFunction::DebugStructFinish(_)) => position
            .checked_sub(3)
            .filter(|position| position.is_multiple_of(2))
            .and_then(|position| position.checked_div(2)),
        StdItem::Fmt(FmtFunction::DebugTupleFinish(_)) => position.checked_sub(2),
        _ => None,
    };
    matches!(
        item,
        StdItem::Fmt(FmtFunction::DebugStructFinish(_) | FmtFunction::DebugTupleFinish(_))
    )
    .then(|| {
        arguments
            .iter()
            .enumerate()
            .map(
                |(position, argument)| match field(position).and_then(|field| proofs.get(field)) {
                    Some(proof) => (shown(argument, proof), true),
                    None => (*argument, false),
                },
            )
            .collect()
    })
}

/// What `proof` writes of `field`, which the references around it lend.
fn shown<'ir>(field: &'ir Expression, proof: &Proof) -> &'ir Expression {
    let mut reached = without_copy(field.unscoped());
    loop {
        if reached.ty == proof.trait_ref.self_ty {
            return reached;
        }
        let (ExpressionKind::Borrow { place: within, .. }
        | ExpressionKind::Coerce {
            operand: within, ..
        }
        | ExpressionKind::Deref(within)) = &reached.kind
        else {
            return field;
        };
        reached = without_copy(within.unscoped());
    }
}
