//! Where a place a raw pointer is made of lies, which the pointer keeps as its address where
//! TypeScript holds what it points at by value: in storage the runtime reserves for each variable
//! of the body a pointer or a trait object is made of a place of, at the offset rustc lays the
//! place out at, in the storage a pointer it is read through keeps, or in that of the place a
//! reference local of the body was made of (`rydshift_ir::places`).

use std::collections::{BTreeMap, HashSet};

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::body::Body;
use rydshift_ir::call::{CallItem, TraitId};
use rydshift_ir::coercion::PlaceWithin;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{
    AddressedPlaces, PlaceRoot, place_root, pointer_local, referring_local, scoped_value,
};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::access::without_copy;
use crate::names::value_case;

pub(crate) const UNPLACED: &str = "rydshift: a raw pointer, or a trait object, made of a place TypeScript holds by value and cannot name, in a crate that reads the address of a pointer to what it points at";

/// The storage of the body being generated, and where the places its reference locals refer to
/// lie.
#[derive(Default)]
pub(crate) struct PlaceAddresses {
    places: AddressedPlaces,
    /// The name of each variable's storage, once the body begins with it.
    storage: BTreeMap<LocalId, String>,
    /// Each reference local whose place is known, by the name of where it lies.
    known: BTreeMap<LocalId, String>,
}

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// Starts what `body` reserves storage for and keeps the places of.
    pub(crate) fn start_place_addresses(&self, body: &Body) {
        *self.place_addresses.borrow_mut() = PlaceAddresses {
            places: AddressedPlaces::of(body),
            storage: BTreeMap::new(),
            known: BTreeMap::new(),
        };
    }

    /// The storage of the body's variables that pointers are made of places of, which a
    /// function's body begins with.
    pub(crate) fn place_storage(&self) -> Vec<Statement<'a>> {
        let sizes: Vec<(LocalId, u64)> = self
            .place_addresses
            .borrow()
            .places
            .storage
            .iter()
            .map(|(local, size)| (*local, *size))
            .collect();
        let mut statements = Vec::new();
        for (local, size) in sizes {
            let wanted = self
                .body
                .get()
                .and_then(|body| body.local(local))
                .map_or_else(|| "place".to_owned(), |declared| value_case(&declared.name));
            let name = self.temp(&format!("{wanted}Address"));
            let reserved = self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "storage"),
                [self.js.bigint(&size.to_string())],
            );
            statements.push(self.js.let_decl(&name, None, Some(reserved), true));
            self.place_addresses
                .borrow_mut()
                .storage
                .insert(local, name);
        }
        statements
    }

    /// Where `place` lies, `within` its variable or referent: `None` where it cannot be named.
    pub(crate) fn place_address(
        &self,
        place: &Expression,
        within: Option<PlaceWithin>,
    ) -> Option<JsExpression<'a>> {
        let (root, part) = place_root(place)?;
        let lying = self.root_address(&root)?;
        if !part {
            return Some(lying);
        }
        let within = within?;
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "at"),
            [lying, self.js.bigint(&within.offset.to_string())],
        ))
    }

    /// Where what the reference `reference` refers to lies: `None` where it cannot be named.
    pub(crate) fn referent_address(&self, reference: &Expression) -> Option<JsExpression<'a>> {
        let reference = without_copy(reference);
        match &reference.kind {
            ExpressionKind::Borrow { place, .. } => self.place_address(place, None),
            _ => self.root_address(&PlaceRoot::Referred(reference)),
        }
    }

    /// `ptr.placeAddress(local)`, of the pointer `local`.
    fn pointer_place(&self, local: LocalId) -> Option<JsExpression<'a>> {
        let name = self.local_name(local)?;
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "placeAddress"),
            [self.js.ident(&name)],
        ))
    }

    fn root_address(&self, root: &PlaceRoot<'_>) -> Option<JsExpression<'a>> {
        // A reference local that keeps the place it was made of says where that place lies.
        if let PlaceRoot::Referred(inner) = root
            && let Some(local) = referring_local(inner)
            && self.holds_addressed(inner)
            && let Type::Reference { pointee, .. } = &inner.ty
        {
            return self.addressed_place(local, pointee, inner.span);
        }
        // A mutable reference to a value the crate reads the addresses of is placed where it is
        // made, so a local that holds one says where its place lies.
        if let PlaceRoot::Referred(inner) = root
            && let Some(local) = referring_local(inner)
            && let Type::Reference {
                mutable: true,
                pointee,
            } = &inner.ty
            && self.addressed_mutable_pointee(pointee)
        {
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "placeOf"),
                [self.js.ident(&self.local_name(local)?)],
            ));
        }
        let addresses = self.place_addresses.borrow();
        match root {
            PlaceRoot::Variable(local) => Some(self.js.ident(addresses.storage.get(local)?)),
            PlaceRoot::Referred(inner) => match pointer_local(inner) {
                Some(local) => self.pointer_place(local),
                None => Some(
                    self.js
                        .ident(addresses.known.get(&referring_local(inner)?)?),
                ),
            },
        }
    }

    /// After `let local = initializer`, where the place `local` refers to lies, where a pointer
    /// or a trait object is made through it and it is never given another reference.
    pub(crate) fn keep_referent(&self, local: LocalId, initializer: &Expression) {
        let declared = self.body.get().and_then(|body| body.local(local));
        let Some(declared) = declared else {
            return;
        };
        if declared.mutable
            || !self
                .place_addresses
                .borrow()
                .places
                .referring
                .contains(&local)
        {
            return;
        }
        let Some(lying) = self.referent_address(scoped_value(initializer)) else {
            return;
        };
        let name = self.temp(&format!("{}Referent", value_case(&declared.name)));
        self.push(self.js.let_decl(&name, None, Some(lying), true));
        self.place_addresses.borrow_mut().known.insert(local, name);
    }

    /// The address of a pointer to `pointee` is read.
    pub(crate) fn address_read(&self, pointee: &Type) {
        self.addresses.borrow_mut().read(pointee);
    }

    /// A pointer to `pointee` is made at `span` of a place that cannot be named.
    pub(crate) fn unplaced(&self, pointee: &Type, span: SpanId) {
        self.addresses.borrow_mut().unplaced(pointee.clone(), span);
    }

    /// `made`, the trait object `operand` is made into, of type `object`, at where the value it
    /// refers to lies, where TypeScript holds that value by value.
    pub(crate) fn placed_object(
        &self,
        made: JsExpression<'a>,
        operand: &Expression,
        object: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (
            Type::Reference { pointee, .. },
            Type::Reference {
                pointee: trait_object,
                ..
            },
        ) = (&operand.ty, object)
        else {
            return made;
        };
        if !matches!(trait_object.as_ref(), Type::TraitObject(_)) {
            return made;
        }
        if !self.reference_is_boxed(pointee) {
            return made;
        }
        let Some(lying) = self.referent_address(operand) else {
            self.unplaced(trait_object, span);
            return made;
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "dynPlaced"),
            [made, lying],
        )
    }

    /// `made`, the pointer `operand` is made as, at where its place lies, `within` what it is a
    /// part of, where TypeScript holds what it points at by value.
    pub(crate) fn placed_pointer(
        &self,
        made: JsExpression<'a>,
        operand: &Expression,
        within: Option<PlaceWithin>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Type::Reference { pointee, .. } = &operand.ty else {
            return made;
        };
        if !self.reference_is_boxed(pointee)
            || matches!(pointee.as_ref(), Type::Str | Type::Slice(_))
        {
            return made;
        }
        let lying = match &without_copy(operand).kind {
            ExpressionKind::Borrow { place, .. } => self.place_address(place, within),
            _ => self.referent_address(operand),
        };
        let Some(lying) = lying else {
            self.unplaced(pointee, span);
            return made;
        };
        let placing = if matches!(
            pointee.as_ref(),
            Type::Parameter(_) | Type::Projection { .. }
        ) {
            "placedGeneric"
        } else {
            "placed"
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, placing),
            [made, lying],
        )
    }
}
