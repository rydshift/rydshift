//! What a call in bytes writes of each argument: the value, or, for a mutable reference, what it
//! borrows, which is read back into the place it was borrowed from however the call ends.

use rydshift_ir::item::Lending;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::proxied::{CallProxies, SLOT_MOVING, SLOT_READING};
use super::{FreshNames, island_member};
use crate::SwiftCodegen;
use crate::island::wire::{codecs, decoded};
use crate::runtime::island::{Codec, IslandMember};
use crate::swift::{Expression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

/// An argument of a call in bytes: the codec it is written with, the value written, and what
/// reads it back into the place it was lent from, where it was lent to be changed.
pub(super) struct Lent {
    pub(super) codec: Expression,
    pub(super) value: Expression,
    pub(super) back: Vec<Statement>,
}

/// Where an argument of a call in bytes is written: the reader what it lent to change is read
/// back from, the call's place, and the proxies of a call of a generic export.
pub(super) struct Call<'call, 'proxied> {
    pub(super) changed: &'call str,
    pub(super) place: SpanId,
    pub(super) proxies: Option<&'call CallProxies<'proxied>>,
}

impl SwiftCodegen<'_> {
    /// Whether a value of `ty` stays in the island, generated code holding it by a handle.
    pub(in crate::island) fn stays_in_island(&self, ty: &Type) -> bool {
        matches!(ty, Type::Adt(symbol, _, _)
            if self.context.index.adt(*symbol).is_some_and(|adt| adt.fields().is_none()))
    }

    /// How the argument `name`, of type `ty`, is written for the island, and, where it is a
    /// mutable reference, read back from the call's reader. A value of a slot of the call's
    /// proxies inside what is lent is lent with it; inside what is moved or lent to change, it
    /// is the island's for the call.
    pub(super) fn lent(
        &self,
        ty: &Type,
        name: &str,
        lending: Lending,
        names: &mut impl FreshNames,
        call: &Call<'_, '_>,
    ) -> Option<Lent> {
        if let Type::Reference {
            mutable: true,
            pointee,
        } = ty
            && !self.kept_elements(pointee)
        {
            return self.lent_to_change(pointee, name, lending, names, call);
        }
        let member = match ty {
            Type::Reference { mutable: false, .. } => SLOT_READING,
            _ => SLOT_MOVING,
        };
        Some(Lent {
            codec: self.call_codec(call.proxies, member, ty, call.place)?,
            value: Expression::name(name),
            back: Vec::new(),
        })
    }

    /// How the argument `name`, a mutable reference to a `pointee`, is written for the island
    /// and read back from `changed`. A formatter crosses as how it formats, and what the island
    /// wrote is written to it. A value that stays in the island is changed where it is: its
    /// handle is all that crosses. A mutable slice is a window whose elements are set one by
    /// one; an object of the runtime's is the object, which takes what comes back in place; any
    /// other place is a `MutRef`, whose value is set.
    fn lent_to_change(
        &self,
        pointee: &Type,
        name: &str,
        lending: Lending,
        names: &mut impl FreshNames,
        call: &Call<'_, '_>,
    ) -> Option<Lent> {
        let Call {
            changed,
            place,
            proxies,
        } = *call;
        let value = Expression::name(name);
        // A place taken `inout` is the value itself; any other is a `MutRef` of it.
        let held = match lending {
            Lending::Passed => value.clone(),
            Lending::Kept => value.clone().member("value"),
        };
        if let Type::Std(StdType::Formatter, _) = pointee {
            return Some(Lent {
                codec: island_member(IslandMember::Formatter),
                value: value.clone(),
                back: vec![Statement::Expression(
                    island_member(IslandMember::Formatted)
                        .call(vec![value, decoded(codecs(Codec::Text), changed)])
                        .tried(),
                )],
            });
        }
        if self.stays_in_island(pointee) {
            return Some(Lent {
                codec: self.island_codec(pointee, place)?,
                value: held,
                back: Vec::new(),
            });
        }
        if let Type::Slice(element) = pointee {
            let element = self.call_codec(proxies, SLOT_MOVING, element, place)?;
            let written = names.fresh("written");
            let position = names.fresh("position");
            return Some(Lent {
                codec: codecs(Codec::Slice).call(vec![element.clone()]),
                value: value.clone().member("shared"),
                back: vec![
                    Statement::Let {
                        name: written.clone(),
                        ty: None,
                        // A slice is written back as a slice: its elements alone.
                        value: Some(decoded(codecs(Codec::Slice).call(vec![element]), changed)),
                    },
                    Statement::ForIn {
                        label: None,
                        name: position.clone(),
                        ty: SwiftType::named("Swift", &["Int"]),
                        sequence: Expression::Binary {
                            operator: "..<",
                            lhs: Box::new(Expression::index(0)),
                            rhs: Box::new(value.clone().member("count")),
                        },
                        body: vec![Statement::Assign {
                            target: Expression::Subscript {
                                base: Box::new(value),
                                index: Box::new(Expression::name(&position)),
                            },
                            value: Expression::Subscript {
                                base: Box::new(Expression::Name(written)),
                                index: Box::new(Expression::Name(position)),
                            },
                        }],
                    },
                ],
            });
        }
        let codec = self.call_codec(proxies, SLOT_MOVING, pointee, place)?;
        let back = decoded(codec.clone(), changed);
        if mutable_reference_is_object(pointee) {
            return Some(Lent {
                codec,
                value: value.clone(),
                back: vec![Statement::Assign {
                    target: Expression::name("_"),
                    value: value.member("replace").call_labelled("with", back),
                }],
            });
        }
        Some(Lent {
            codec,
            value: held.clone(),
            back: vec![Statement::Assign {
                target: held,
                value: back,
            }],
        })
    }
}
