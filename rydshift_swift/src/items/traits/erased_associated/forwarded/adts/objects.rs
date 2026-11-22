//! A trait object of a trait of the crate's that a forwarding enum's requirement takes or gives,
//! of the protocol's associated types as one side holds them and as the other does: the module's
//! crossed conformer of the trait's object protocol (`items/objects/declaration/crossed.rs`),
//! generic at the members the object fixes on the side it reaches and on the original's, which
//! holds the original and a closure for each value a requirement of it takes or gives that names
//! a member, made one of the other as the enum makes any value of its requirements.

use rydshift_ir::symbol::SpanId;

use super::super::leaves::renamed_leaves;
use crate::SwiftCodegen;
use crate::items::objects::{CrossingWay, ORIGINAL};
use crate::items::recast::{Leaf, Remade, recast_through};
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Cast, Expression, Statement, Type as SwiftType};

/// The protocol and members of `ty`, an existential of an object protocol.
fn existential(ty: &SwiftType) -> Option<(&[String], &[SwiftType])> {
    let SwiftType::Existential(inner) = ty else {
        return None;
    };
    match inner.as_ref() {
        SwiftType::Named { path, arguments } => Some((path, arguments)),
        SwiftType::Member { .. }
        | SwiftType::Tuple(_)
        | SwiftType::Metatype(_)
        | SwiftType::Function { .. }
        | SwiftType::Conforming
        | SwiftType::Existential(_)
        | SwiftType::Opaque(_) => None,
    }
}

/// `value`, an object of the existential `from`, as one of `to`, the same object protocol at
/// other members: the crossed conformer of the trait, each value it crosses made the other's by
/// `remade` and Swift's cast at `leaf`. None where either is no object of a trait of the crate's,
/// or the trait's methods have bounds of their own, whose witnesses at the original's members
/// the conformer is generic at.
pub(super) fn crossed_object(
    codegen: &SwiftCodegen<'_>,
    place: SpanId,
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
    leaf: Leaf<'_>,
    remade: &dyn Remade,
) -> Option<Expression> {
    let (path, originals) = existential(from)?;
    let (reached_path, reached) = existential(to)?;
    if path != reached_path || originals.len() != reached.len() {
        return None;
    }
    let symbol = codegen.object_trait_at(path)?;
    let crossing = codegen.crossed_object(symbol, Vec::new(), place)?;
    if !crossing.slots.is_empty() {
        return None;
    }
    let at = |members: &[SwiftType], ty: &SwiftType| {
        renamed_leaves(ty, &crossing.member_names, &|name: &str| {
            crossing
                .member_names
                .iter()
                .position(|member| member == name)
                .and_then(|position| members.get(position))
                .cloned()
                .unwrap_or_else(|| SwiftType::named(name, &[]))
        })
    };
    let mut handed = vec![Argument {
        label: Some(ORIGINAL.to_owned()),
        value,
    }];
    for each in &crossing.crossings {
        let side = at(reached, &each.side);
        let original = at(originals, &each.side);
        let (taken, given, throws) = match each.way {
            CrossingWay::Taken => (side, original, true),
            CrossingWay::PlacedIn => (side, original, false),
            CrossingWay::Given => (original, side, true),
            CrossingWay::PlacedBack => (original, side, false),
        };
        let made = recast_through(Expression::name("part"), &taken, &given, leaf, remade)?;
        handed.push(Argument {
            label: Some(each.label.clone()),
            value: Expression::Closure {
                params: vec![("part".to_owned(), taken)],
                throws: throws.then(panics),
                output: given,
                body: vec![Statement::Return(Some(made))],
            },
        });
    }
    let mut arguments = reached.to_vec();
    arguments.extend(originals.iter().cloned());
    let made = Expression::TypeName(SwiftType::Named {
        path: crossing.path,
        arguments,
    })
    .call_with(handed);
    Some(Expression::Cast {
        value: Box::new(made),
        ty: to.clone(),
        cast: Cast::Up,
    })
}
