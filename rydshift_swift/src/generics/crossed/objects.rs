//! A trait object of a trait of the crate's crossing a call, where it names a closure the two
//! sides hold otherwise: the module's conformer of the trait's object protocol, generic at the
//! types the side it reaches holds the object's members as and at the original's, made of the
//! original and of a closure crossing each value a requirement takes or gives that names a member
//! (`items/objects/declaration/crossed.rs`). The original is dropped where the conformer is.

use rydshift_ir::call::TraitId;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{CROSSING, Instantiation, Toward};
use crate::body::Lowering;
use crate::items::objects::{CrossingWay, ORIGINAL};
use crate::swift::{Argument, Cast, Expression as SwiftExpression, Type as SwiftType};

impl Lowering<'_, '_> {
    /// `value`, an object of `declared`, of a trait of the crate's, as the side `toward` holds it.
    pub(super) fn crossed_object(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Type::TraitObject(object) = declared else {
            return self.module.unsupported(Some(span), CROSSING);
        };
        let TraitId::User(symbol) = object.trait_id else {
            return self.module.unsupported(Some(span), CROSSING);
        };
        let shape = self.module.object_shape_at(symbol, Some(span))?;
        let crossing = self.module.crossed_object(symbol, span)?;
        let mut members = Vec::new();
        for associated in &shape.associated {
            let Some(member) = associated.fixed(object) else {
                self.module.error(
                    span,
                    "rydshift: a trait object crossing generic code that leaves a member of its trait open",
                );
                return None;
            };
            members.push((associated.name.clone(), member.clone()));
        }
        let mut reached = Vec::new();
        let mut originals = Vec::new();
        for (_, member) in &members {
            let (from, to) = self.sides(member, instantiation, toward, span)?;
            reached.push(to);
            originals.push(from);
        }
        let mut handed = vec![Argument {
            label: Some(ORIGINAL.to_owned()),
            value,
        }];
        for each in &crossing.crossings {
            // What the conformer's closure crosses, a type of the callee's.
            let crossed = each.declared.with_parameters(&|parameter| {
                members
                    .iter()
                    .find(|(name, _)| *name == parameter.name)
                    .map(|(_, member)| member.clone())
            });
            let made = match each.way {
                CrossingWay::Taken => {
                    self.crossing(&crossed, instantiation, toward.back(), span)?
                }
                CrossingWay::Given => self.crossing(&crossed, instantiation, toward, span)?,
                CrossingWay::PlacedIn => {
                    self.placed_crossing(&crossed, instantiation, toward.back(), span)?
                }
                CrossingWay::PlacedBack => {
                    self.placed_crossing(&crossed, instantiation, toward, span)?
                }
            };
            handed.push(Argument {
                label: Some(each.label.clone()),
                value: made,
            });
        }
        let (_, to) = self.sides(declared, instantiation, toward, span)?;
        reached.extend(originals);
        let made = SwiftExpression::TypeName(SwiftType::Named {
            path: crossing.path.clone(),
            arguments: reached,
        })
        .call_with(handed);
        Some(SwiftExpression::Cast {
            value: Box::new(made),
            ty: to,
            cast: Cast::Up,
        })
    }
}
