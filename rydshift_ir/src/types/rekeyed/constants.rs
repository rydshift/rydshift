//! A constant built of parts or computed of const parameters, as another build numbers the items
//! it names: the expression that makes it, and its key. rustc's spelling of a value names no item
//! by id; a computed constant's key names the item its body is nested in and what it is given.

use super::{Map, Unmapped, argument, constant, parameter, proofs, symbol};
use crate::call::{ComputedKey, ConstKey};
use crate::coercion::CoercionKind;
use crate::expression::{Expression, ExpressionKind, GivenConstant, Literal};

/// `key` with each item it names named by the id `map` gives it.
pub(super) fn key(map: Map<'_>, key: &ConstKey) -> Result<ConstKey, Unmapped> {
    match key {
        ConstKey::Spelled(_) => Ok(key.clone()),
        ConstKey::Computed(computed) => computed_key(map, computed).map(ConstKey::Computed),
    }
}

fn computed_key(map: Map<'_>, key: &ComputedKey) -> Result<ComputedKey, Unmapped> {
    Ok(ComputedKey {
        item: symbol(map, key.item)?,
        path: key.path.clone(),
        given: key
            .given
            .iter()
            .map(|given| given.as_ref().map(|value| argument(map, value)).transpose())
            .collect::<Result<_, Unmapped>>()?,
    })
}

fn literal(map: Map<'_>, value: &Literal) -> Result<Literal, Unmapped> {
    match value {
        Literal::ConstParameter(id) => parameter(map, id).map(Literal::ConstParameter),
        Literal::Unit
        | Literal::Bool(_)
        | Literal::Char(_)
        | Literal::Str(_)
        | Literal::Bytes(_)
        | Literal::CStr(_)
        | Literal::Int { .. }
        | Literal::Float(_)
        | Literal::Std(_) => Ok(value.clone()),
    }
}

fn given(map: Map<'_>, given: &GivenConstant) -> Result<GivenConstant, Unmapped> {
    Ok(GivenConstant {
        param: parameter(map, &given.param)?,
        ty: given.ty.rekeyed(map)?,
        argument: constant(map, &given.argument)?,
    })
}

fn boxed(map: Map<'_>, part: &Expression) -> Result<Box<Expression>, Unmapped> {
    expression(map, part).map(Box::new)
}

fn all(map: Map<'_>, parts: &[Expression]) -> Result<Vec<Expression>, Unmapped> {
    parts.iter().map(|part| expression(map, part)).collect()
}

/// `made`, a constant's expression, with each item it names named by the id `map` gives it. A
/// constant is made of literals, tuples, arrays, borrows, unsizings and values of the crate's
/// types, or computed of operations on const parameters and constants computed in a body; any
/// other expression is no constant's.
pub(super) fn expression(map: Map<'_>, made: &Expression) -> Result<Expression, Unmapped> {
    let kind = match &made.kind {
        ExpressionKind::Literal(value) => ExpressionKind::Literal(literal(map, value)?),
        ExpressionKind::Computed {
            key: computed,
            constants,
        } => ExpressionKind::Computed {
            key: computed_key(map, computed)?,
            constants: constants
                .iter()
                .map(|value| given(map, value))
                .collect::<Result<_, Unmapped>>()?,
        },
        ExpressionKind::Unary {
            op,
            operand,
            caller,
        } => ExpressionKind::Unary {
            op: *op,
            operand: boxed(map, operand)?,
            caller: *caller,
        },
        ExpressionKind::Cast(operand) => ExpressionKind::Cast(boxed(map, operand)?),
        ExpressionKind::Coerce {
            kind: CoercionKind::Unsize,
            operand,
        } => ExpressionKind::Coerce {
            kind: CoercionKind::Unsize,
            operand: boxed(map, operand)?,
        },
        ExpressionKind::Binary {
            op,
            lhs,
            rhs,
            proof,
            caller,
        } => ExpressionKind::Binary {
            op: *op,
            lhs: boxed(map, lhs)?,
            rhs: boxed(map, rhs)?,
            proof: proof
                .as_deref()
                .map(|operator| proofs::one(map, operator).map(Box::new))
                .transpose()?,
            caller: *caller,
        },
        ExpressionKind::Borrow { mutable, place } => ExpressionKind::Borrow {
            mutable: *mutable,
            place: boxed(map, place)?,
        },
        ExpressionKind::Tuple(parts) => ExpressionKind::Tuple(all(map, parts)?),
        ExpressionKind::Array(parts) => ExpressionKind::Array(all(map, parts)?),
        ExpressionKind::Adt {
            symbol: item,
            variant,
            destructor,
            fields,
            base,
            copied_base_fields,
            bound_parts,
            proofs: bounds,
        } => ExpressionKind::Adt {
            symbol: symbol(map, *item)?,
            variant: *variant,
            destructor: destructor.as_ref().map(proofs::destructor).transpose()?,
            fields: fields
                .iter()
                .map(|(index, field)| Ok((*index, expression(map, field)?)))
                .collect::<Result<_, Unmapped>>()?,
            base: base.as_deref().map(|whole| boxed(map, whole)).transpose()?,
            copied_base_fields: copied_base_fields.clone(),
            bound_parts: proofs::all(map, bound_parts)?,
            proofs: proofs::all(map, bounds)?,
        },
        ExpressionKind::Coerce { .. }
        | ExpressionKind::Local(_)
        | ExpressionKind::Item(_)
        | ExpressionKind::Static(_)
        | ExpressionKind::StaticMut(_)
        | ExpressionKind::Function(_)
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Constant { .. }
        | ExpressionKind::TraitFunction { .. }
        | ExpressionKind::Copy { .. }
        | ExpressionKind::Logical { .. }
        | ExpressionKind::Let { .. }
        | ExpressionKind::Call { .. }
        | ExpressionKind::CallValue { .. }
        | ExpressionKind::Closure { .. }
        | ExpressionKind::Yield(_)
        | ExpressionKind::Try { .. }
        | ExpressionKind::Scope { .. }
        | ExpressionKind::Temporary { .. }
        | ExpressionKind::If { .. }
        | ExpressionKind::Match { .. }
        | ExpressionKind::For { .. }
        | ExpressionKind::Loop { .. }
        | ExpressionKind::Labelled { .. }
        | ExpressionKind::Break { .. }
        | ExpressionKind::Continue { .. }
        | ExpressionKind::Block(_)
        | ExpressionKind::Assign { .. }
        | ExpressionKind::AssignOp { .. }
        | ExpressionKind::Return(_)
        | ExpressionKind::Deref(_)
        | ExpressionKind::Repeat { .. }
        | ExpressionKind::StdAdt { .. }
        | ExpressionKind::Range { .. }
        | ExpressionKind::Index { .. }
        | ExpressionKind::TupleField { .. }
        | ExpressionKind::Field { .. }
        | ExpressionKind::StdField { .. }
        | ExpressionKind::FormatArguments { .. }
        | ExpressionKind::IntegerCrossing { .. } => return Err(Unmapped::NoConstant),
    };
    Ok(Expression {
        kind,
        ty: made.ty.rekeyed(map)?,
        span: made.span,
    })
}

#[cfg(test)]
mod tests {
    use super::{expression, key};
    use crate::call::{ComputedKey, ConstArgument, ConstKey};
    use crate::expression::{Expression, ExpressionKind, GivenConstant, Literal};
    use crate::generics::{GenericArgument, GenericParamId, ParamOwner};
    use crate::link::ItemPath;
    use crate::symbol::{CrateKey, SpanId, SymbolId};
    use crate::types::{IntType, Type, Tys, Unmapped};

    fn item(krate: u64, index: usize) -> SymbolId {
        SymbolId {
            krate: CrateKey(krate),
            index,
        }
    }

    fn moved(item_of: SymbolId) -> Option<SymbolId> {
        (item_of.krate == CrateKey(1)).then_some(item(9, item_of.index))
    }

    fn made(kind: ExpressionKind, ty: Type) -> Expression {
        Expression {
            kind,
            ty,
            span: SpanId {
                krate: CrateKey(1),
                index: 0,
            },
        }
    }

    fn grid(of: SymbolId, size: u128) -> Expression {
        let count = made(
            ExpressionKind::Literal(Literal::Int {
                magnitude: size,
                negative: false,
            }),
            Type::Int(IntType::Usize),
        );
        made(
            ExpressionKind::Adt {
                symbol: of,
                variant: 0,
                destructor: None,
                fields: vec![(0, count)],
                base: None,
                copied_base_fields: Vec::new(),
                bound_parts: Vec::new(),
                proofs: Vec::new(),
            },
            Type::Adt(of, Tys::empty(), Box::default()),
        )
    }

    /// The key of the first constant of the function `of`, given a lifetime and the type `given`.
    fn computed_at(of: SymbolId, given: SymbolId) -> ComputedKey {
        ComputedKey {
            item: of,
            path: ItemPath("::f::{constant#0}".to_owned()),
            given: vec![
                None,
                Some(GenericArgument::Type(Type::Adt(
                    given,
                    Tys::empty(),
                    Box::default(),
                ))),
            ],
        }
    }

    #[test]
    fn a_key_names_each_item_again() {
        let published = ConstKey::Computed(computed_at(item(1, 6), item(1, 4)));
        let wanted = ConstKey::Computed(computed_at(item(9, 6), item(9, 4)));
        assert_eq!(key(&moved, &published), Ok(wanted));
        let spelled = ConstKey::Spelled("Grid { size: 3 }".to_owned());
        assert_eq!(key(&moved, &spelled), Ok(spelled.clone()));
        assert_eq!(key(&|_| None, &published), Err(Unmapped::Item(item(1, 6))));
    }

    #[test]
    fn a_built_constant_names_its_type_again() {
        let rekeyed = expression(&moved, &grid(item(1, 2), 3));
        let Ok(rekeyed) = rekeyed else {
            panic!("the constant is not named again: {rekeyed:?}");
        };
        assert!(matches!(
            rekeyed.kind,
            ExpressionKind::Adt { symbol, .. } if symbol == item(9, 2)
        ));
        assert_eq!(
            rekeyed.ty,
            Type::Adt(item(9, 2), Tys::empty(), Box::default())
        );
    }

    #[test]
    fn a_computed_constant_names_what_it_is_given_again() {
        let parameter = GenericParamId {
            index: 0,
            name: "N".to_owned(),
            is_self: false,
            owner: ParamOwner::Item(item(1, 6)),
        };
        let computed = made(
            ExpressionKind::Computed {
                key: computed_at(item(1, 6), item(1, 4)),
                constants: vec![GivenConstant {
                    param: parameter.clone(),
                    ty: Type::Int(IntType::Usize),
                    argument: ConstArgument::Parameter(parameter),
                }],
            },
            Type::Int(IntType::Usize),
        );
        let rekeyed = expression(&moved, &computed);
        let Ok(Expression {
            kind: ExpressionKind::Computed { key, constants },
            ..
        }) = rekeyed
        else {
            panic!("the constant is not named again: {rekeyed:?}");
        };
        assert_eq!(key, computed_at(item(9, 6), item(9, 4)));
        assert!(constants.iter().all(|given| matches!(
            given.param.owner,
            ParamOwner::Item(owner) if owner == item(9, 6)
        )));
    }

    #[test]
    fn an_expression_no_constant_is_made_of_is_refused() {
        let read = made(ExpressionKind::Item(item(1, 2)), Type::Unit);
        assert!(matches!(
            expression(&moved, &read),
            Err(Unmapped::NoConstant)
        ));
    }
}
