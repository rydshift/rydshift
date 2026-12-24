//! A borrow of a part of a temporary: the temporary lies where nothing else does, as a whole one
//! borrowed does, in the constant rustc promotes it to or in the slot it gives it, and the part
//! lies at its offset in it.

use super::roots::{temporary, uncopied};
use crate::expression::{Expression, ExpressionKind};
use crate::types::Type;

/// The temporary `place` is a part of through fields and elements of arrays, where it is one, as
/// `&CONSTANT.field` and `&(1, 2).1` borrow a part of a value made for the borrow.
pub fn temporary_root(place: &Expression) -> Option<&Expression> {
    let mut current = uncopied(place);
    let mut part = false;
    loop {
        match &current.kind {
            ExpressionKind::Scope { value, .. } => current = uncopied(value),
            ExpressionKind::Field { base, .. } | ExpressionKind::TupleField { base, .. } => {
                part = true;
                current = uncopied(base);
            }
            ExpressionKind::Index { base, .. } if matches!(base.ty, Type::Array { .. }) => {
                part = true;
                current = uncopied(base);
            }
            _ => return (part && temporary(current)).then_some(current),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::temporary_root;
    use crate::expression::{Expression, ExpressionKind, Literal};
    use crate::symbol::{CrateKey, LocalId, SpanId};
    use crate::types::{Type, Tys};

    fn pair() -> Type {
        Type::Tuple(Tys::new(vec![Type::Bool, Type::Bool]))
    }

    fn at(kind: ExpressionKind, ty: Type) -> Expression {
        Expression {
            kind,
            ty,
            span: SpanId {
                krate: CrateKey(0),
                index: 0,
            },
        }
    }

    fn field_of(base: Expression) -> Expression {
        at(
            ExpressionKind::TupleField {
                base: Box::new(base),
                index: 1,
            },
            Type::Bool,
        )
    }

    #[test]
    fn a_part_of_a_made_value_is_of_it() {
        let made = at(
            ExpressionKind::Tuple(vec![
                at(ExpressionKind::Literal(Literal::Bool(true)), Type::Bool),
                at(ExpressionKind::Literal(Literal::Bool(false)), Type::Bool),
            ]),
            pair(),
        );
        let part = field_of(made);
        assert!(temporary_root(&part).is_some());
    }

    #[test]
    fn a_part_of_a_variable_or_a_whole_value_is_of_none() {
        let part = field_of(at(ExpressionKind::Local(LocalId(0)), pair()));
        assert!(temporary_root(&part).is_none());
        let whole = at(ExpressionKind::Literal(Literal::Bool(true)), Type::Bool);
        assert!(temporary_root(&whole).is_none());
    }
}
