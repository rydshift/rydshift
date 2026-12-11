//! Where a place a raw pointer is made of lies, which the pointer keeps as its address where
//! Swift holds what it points at by value: in storage the runtime reserves for each variable of
//! the body a pointer or a trait object is made of a place of, at the offset rustc lays the
//! place out at, in the storage a pointer it is read through keeps, or in that of the place a
//! reference local of the body was made of (`rydshift_ir::places`).

use std::collections::{BTreeMap, BTreeSet};

use rydshift_ir::body::Body;
use rydshift_ir::coercion::{CoercionKind, PlaceWithin, Replaced};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{AddressedPlaces, PlaceRoot, place_root, scoped_value};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::Lowering;
use super::names::Names;
use super::references::without_copy;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};
use crate::types::Addressing;

pub(crate) const UNPLACED: &str = "rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at";

/// The storage a body reserves for its variables that pointers are made of places of, and the
/// reference locals whose places it keeps where they lie.
#[derive(Default)]
pub(crate) struct PlaceAddresses {
    /// Each variable's storage: its name and its size in bytes.
    storage: BTreeMap<LocalId, (String, u64)>,
    /// The reference locals a pointer or a trait object is made of what they refer to through.
    referring: BTreeSet<LocalId>,
    /// Each of those whose place is known, by the name of where it lies.
    known: BTreeMap<LocalId, String>,
    /// Whether the body's statements begin with the storage, which a body lowered as a function
    /// declares and one lowered elsewhere does not.
    declared: bool,
}

impl PlaceAddresses {
    /// What `body` reserves storage for and keeps the places of, named among `names`.
    pub(crate) fn of(body: &Body, names: &mut Names) -> Self {
        let AddressedPlaces { storage, referring } = AddressedPlaces::of(body);
        let storage = storage
            .into_iter()
            .map(|(local, size)| {
                let wanted = body
                    .local(local)
                    .map_or("place", |declared| declared.name.as_str());
                (local, (names.fresh(&format!("{wanted}Address")), size))
            })
            .collect();
        PlaceAddresses {
            storage,
            referring,
            known: BTreeMap::new(),
            declared: false,
        }
    }
}

/// The literal `value`.
fn unsigned(value: u64) -> SwiftExpression {
    SwiftExpression::Literal(Literal::Integer {
        magnitude: u128::from(value),
        negative: false,
    })
}

/// `RawPointers.<name>`.
fn raw(name: &str) -> SwiftExpression {
    Runtime::RawPointers.value().member(name)
}

impl<'ir> Lowering<'ir, '_> {
    /// The storage of the body's variables that pointers are made of places of, which a body
    /// lowered as a function begins with.
    pub(crate) fn place_storage(&mut self) -> Vec<Statement> {
        self.place_addresses.declared = true;
        self.place_addresses
            .storage
            .values()
            .map(|(name, size)| Statement::Let {
                name: name.clone(),
                ty: None,
                value: Some(raw("storage").call(vec![unsigned(*size)])),
            })
            .collect()
    }

    /// Where `place` lies, `within` its variable or referent: `None` where Swift cannot name it.
    pub(crate) fn place_address(
        &self,
        place: &'ir Expression,
        within: Option<PlaceWithin>,
    ) -> Option<SwiftExpression> {
        let (root, part) = place_root(place)?;
        let lying = self.root_address(&root)?;
        if !part {
            return Some(lying);
        }
        let within = within?;
        Some(raw("at").call(vec![lying, unsigned(within.offset)]))
    }

    /// Where what the reference `reference` refers to lies: `None` where Swift cannot name it.
    pub(crate) fn referent_address(&self, reference: &'ir Expression) -> Option<SwiftExpression> {
        let reference = without_copy(reference);
        match &reference.kind {
            ExpressionKind::Borrow { place, .. } => self.place_address(place, None),
            ExpressionKind::Local(_) => self.root_address(&PlaceRoot::Referred(reference)),
            ExpressionKind::Coerce {
                kind: CoercionKind::PointerReference { .. },
                operand,
            } => match &without_copy(operand).kind {
                ExpressionKind::Local(local) => {
                    let name = self.locals.get(local)?;
                    Some(raw("placeAddress").call(vec![SwiftExpression::name(name)]))
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn root_address(&self, root: &PlaceRoot<'ir>) -> Option<SwiftExpression> {
        // An async body's machine is declared apart from the function that begins with storage.
        if !self.place_addresses.declared || self.suspending {
            return None;
        }
        match root {
            PlaceRoot::Variable(local) => {
                let (name, _) = self.place_addresses.storage.get(local)?;
                Some(SwiftExpression::name(name))
            }
            PlaceRoot::Referred(inner) => match &without_copy(inner).kind {
                ExpressionKind::Local(local) if matches!(inner.ty, Type::RawPointer { .. }) => {
                    let name = self.locals.get(local)?;
                    Some(raw("placeAddress").call(vec![SwiftExpression::name(name)]))
                }
                ExpressionKind::Local(local) => {
                    let name = self.place_addresses.known.get(local)?;
                    Some(SwiftExpression::name(name))
                }
                _ => None,
            },
        }
    }

    /// After `let local = initializer`, where the place `local` refers to lies, where a pointer
    /// or a trait object is made through it and it is never given another reference.
    pub(crate) fn keep_referent(
        &mut self,
        local: LocalId,
        initializer: &'ir Expression,
        out: &mut Vec<Statement>,
    ) {
        if !self.place_addresses.referring.contains(&local) || self.variable(local) {
            return;
        }
        let Some(lying) = self.referent_address(scoped_value(initializer)) else {
            return;
        };
        let wanted = self
            .body
            .local(local)
            .map_or("referent", |declared| declared.name.as_str());
        let name = self.fresh(&format!("{wanted}Referent"));
        out.push(Statement::Let {
            name: name.clone(),
            ty: Some(SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![Runtime::PlaceAddress.ty(Vec::new())],
            }),
            value: Some(lying),
        });
        self.place_addresses.known.insert(local, name);
    }

    /// The pointer `operand`, a reference, is made, which keeps where the place lies, `within`
    /// what it is a part of, where Swift holds what it points at by value.
    pub(crate) fn reference_pointer(
        &mut self,
        operand: &'ir Expression,
        (replaced, within): (Replaced, Option<PlaceWithin>),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let made = self.unplaced_pointer(operand, replaced, span, out)?;
        let Type::Reference { pointee, .. } = &operand.ty else {
            return Some(made);
        };
        if self.module.pointer_addressing(pointee) != Some(Addressing::Valued) {
            return Some(made);
        }
        let lying = match &without_copy(operand).kind {
            ExpressionKind::Borrow { place, .. } => self.place_address(place, within),
            _ => self.referent_address(operand),
        };
        let Some(lying) = lying else {
            self.unplaced(pointee, span);
            return Some(made);
        };
        Some(made.member("placed").call_labelled("at", lying))
    }

    /// Records that a pointer to `pointee` was made at `span` of a place Swift cannot name.
    pub(crate) fn unplaced(&self, pointee: &Type, span: SpanId) {
        self.module
            .context
            .addresses
            .borrow_mut()
            .unplaced(pointee.clone(), span);
    }
}
