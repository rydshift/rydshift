//! A trait object of a trait of the crate's that a forwarding enum's requirement takes or gives,
//! of the protocol's associated types as one side holds them and as the other does: the module's
//! crossed conformer of the trait's object protocol (`items/objects/declaration/crossed.rs`),
//! generic at the members the object fixes on the side it reaches and on the original's, which
//! holds the original and a closure for each value a requirement of it takes or gives that names
//! a member, made one of the other as the enum makes any value of its requirements. A method of
//! the trait with bounds of its own hands the original's an adapter of each witness its caller
//! hands it, which Swift casts each value of at the other side's members, or, where Swift's cast
//! makes no value of one side's member a value of the other's, which reads each through a
//! recaster of the member the conformer is generic at (`items/recasters.rs`): neither side's
//! proofs decide whether the method is reachable, its caller's do, as the vtable of the object at
//! the types Rust runs it at does.

use rydshift_ir::call::TraitId;
use rydshift_ir::symbol::SpanId;

use super::super::leaves::renamed_leaves;
use crate::SwiftCodegen;
use crate::items::objects::{Bounded, CrossingWay, ORIGINAL};
use crate::items::recast::{Crossing, Leaf, Remade, recast_crossing};
use crate::items::recasters::{Recasting, recaster};
use crate::items::traits::erased_associated::erased_value;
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
        | SwiftType::Any
        | SwiftType::Existential(_)
        | SwiftType::Opaque(_) => None,
    }
}

/// Whether Swift casts a value of `from` to `to`, two forms of a member of an object: the same
/// type, one of them `Any`, a leaf `leaf` casts, or tuples of such parts.
fn castable(from: &SwiftType, to: &SwiftType, leaf: Leaf<'_>) -> bool {
    if from == to || *from == erased_value() || *to == erased_value() || leaf(from, to) {
        return true;
    }
    let (SwiftType::Tuple(froms), SwiftType::Tuple(tos)) = (from, to) else {
        return false;
    };
    froms.len() == tos.len()
        && froms
            .iter()
            .zip(tos)
            .all(|(from, to)| castable(from, to, leaf))
}

/// `value`, an object of the existential `from`, as one of `to`, the same object protocol at
/// other members: the crossed conformer of the trait, each value it crosses made the other's by
/// `remade` and Swift's cast at `leaf`, and, where its methods adapt and Swift's cast makes no
/// value of a member the other side's, each member by a recaster, of which `recasting` names
/// those of the leaves. None where either is no object of a trait of the crate's.
pub(super) fn crossed_object(
    codegen: &SwiftCodegen<'_>,
    place: SpanId,
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
    leaf: Leaf<'_>,
    (remade, recasting): (&dyn Remade, &dyn Recasting),
) -> Option<Expression> {
    let (path, originals) = existential(from)?;
    let (reached_path, reached) = existential(to)?;
    if path != reached_path || originals.len() != reached.len() {
        return None;
    }
    let symbol = codegen.object_trait_at(path)?;
    let bounded = if !codegen.object_bounded(TraitId::User(symbol)) {
        Bounded::Slotted(Vec::new())
    } else if originals
        .iter()
        .zip(reached)
        .all(|(original, side)| castable(side, original, leaf))
    {
        // An adapter reads each value of a witness it adapts back by Swift's cast.
        Bounded::Adapted
    } else {
        Bounded::Recast
    };
    let recasters = match bounded {
        Bounded::Recast => {
            let made: Option<Vec<SwiftType>> = reached
                .iter()
                .zip(originals)
                .map(|(side, original)| recaster(side, original, leaf, recasting))
                .collect();
            let Some(made) = made else {
                return codegen.unsupported(
                    Some(place),
                    "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method that takes or gives a trait object whose trait's methods have bounds of their own, at a type that holds the trait's associated type inside a type no recaster makes again as the other side holds it, reached through a type parameter",
                );
            };
            made
        }
        Bounded::Slotted(_) | Bounded::Adapted => Vec::new(),
    };
    let crossing = codegen.crossed_object(symbol, bounded, place)?;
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
        // What a method takes or gives that holds a `&mut` is in a place both sides reach, as a
        // `&mut` of a vector is the vector itself: each object of the runtime's in it is made a
        // view of the other side's.
        let crossing = match each.way {
            CrossingWay::Taken | CrossingWay::Given => Crossing::of(&each.declared),
            CrossingWay::PlacedIn | CrossingWay::PlacedBack => Crossing::Moved,
        };
        let made = recast_crossing(
            Expression::name("part"),
            (&taken, &given),
            leaf,
            remade,
            crossing,
        )?;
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
    arguments.extend(recasters);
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
