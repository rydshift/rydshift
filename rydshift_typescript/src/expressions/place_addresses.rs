//! Where a place a raw pointer is made of lies, which the pointer keeps as its address where
//! TypeScript holds what it points at by value: in storage the runtime reserves for each variable
//! of the body a pointer or a trait object is made of a place of, at the offset rustc lays the
//! place out at, in the storage a pointer it is read through keeps, or in that of the place a
//! reference local of the body was made of (`rydshift_ir::places`).

use std::collections::{BTreeMap, HashSet};

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::body::Body;
use rydshift_ir::call::{CallItem, TraitId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{
    AddressedPlaces, BorrowSite, PlaceRoot, dereferenced_calls, place_root, pointer_local,
    referring_local, scoped_value, temporary,
};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::access::without_copy;
use super::within::Within;
use crate::names::value_case;

pub(crate) const UNPLACED: &str = "rydshift: a raw pointer, or a trait object, made of a place TypeScript holds by value and cannot name, in a crate that reads the address of a pointer to what it points at";

/// The storage of the body being generated, and where the places its reference locals refer to
/// lie.
#[derive(Default)]
pub(crate) struct PlaceAddresses {
    places: AddressedPlaces,
    /// Each variable's storage, once the body begins with it.
    storage: BTreeMap<LocalId, Storage>,
    /// Each reference local whose place is known, by the name of where it lies.
    known: BTreeMap<LocalId, String>,
    /// The storage of each temporary a borrow is made of, once the body begins with it.
    temporaries: BTreeMap<BorrowSite, String>,
    /// The calls whose reference is only read or written through where it is given.
    dereferenced: HashSet<SpanId>,
}

/// Where a variable a pointer is made of a place of lies.
enum Storage {
    /// In storage the body reserves, by the name it is held in.
    Reserved(String),
    /// In the object the variable holds, which lies where it is wherever it is read, of this
    /// many bytes.
    Object(u64),
}

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// Starts what `body` reserves storage for and keeps the places of.
    pub(crate) fn start_place_addresses(&self, body: &Body) {
        *self.place_addresses.borrow_mut() = PlaceAddresses {
            places: AddressedPlaces::of(
                body,
                &|pointee| self.addressed_pointee(pointee),
                &|pointee| self.addressed_mutable_pointee(pointee),
            ),
            storage: BTreeMap::new(),
            known: BTreeMap::new(),
            temporaries: BTreeMap::new(),
            dereferenced: dereferenced_calls(body),
        };
    }

    /// Whether the reference the call at `span` gives is only read or written through there.
    pub(crate) fn dereferenced_call(&self, span: SpanId) -> bool {
        self.place_addresses.borrow().dereferenced.contains(&span)
    }

    /// The storage of the body's variables that pointers are made of places of, which a
    /// function's body begins with.
    pub(crate) fn place_storage(&self) -> Vec<Statement<'a>> {
        let (sizes, temporaries): (Vec<(LocalId, u64)>, Vec<(BorrowSite, u64)>) = {
            let addresses = self.place_addresses.borrow();
            (
                addresses
                    .places
                    .storage
                    .iter()
                    .map(|(local, size)| (*local, *size))
                    .collect(),
                addresses
                    .places
                    .temporaries
                    .iter()
                    .map(|(site, size)| (*site, *size))
                    .collect(),
            )
        };
        let mut statements = Vec::new();
        // A temporary lies in a slot of its own wherever the borrow is made, as rustc gives it.
        for (site, size) in temporaries {
            let name = self.temp("temporaryAddress");
            statements.push(
                self.js
                    .let_decl(&name, None, Some(self.reserved(size)), true),
            );
            self.place_addresses
                .borrow_mut()
                .temporaries
                .insert(site, name);
        }
        for (local, size) in sizes {
            // A closure's lent local lies where what it lends does, which the closure names.
            if self.place_addresses.borrow().places.lent.contains(&local) {
                continue;
            }
            self.reserve_storage(local, size, &mut statements);
        }
        statements
    }

    /// Reserves the storage of `local`, of `size` bytes, declaring it in `statements`.
    fn reserve_storage(&self, local: LocalId, size: u64, statements: &mut Vec<Statement<'a>>) {
        {
            let declared = self.body.get().and_then(|body| body.local(local));
            // An object has an address of its own, which `&local` is too.
            if declared.is_some_and(|declared| !self.held_by_value(&declared.ty)) {
                self.place_addresses
                    .borrow_mut()
                    .storage
                    .insert(local, Storage::Object(size));
                return;
            }
            let wanted =
                declared.map_or_else(|| "place".to_owned(), |declared| value_case(&declared.name));
            let name = self.temp(&format!("{wanted}Address"));
            statements.push(
                self.js
                    .let_decl(&name, None, Some(self.reserved(size)), true),
            );
            self.place_addresses
                .borrow_mut()
                .storage
                .insert(local, Storage::Reserved(name));
        }
    }

    /// Where `local`, the local a closure reads `lent`, a part of a local it borrows shared,
    /// through, lies: where that part does, or storage of its own where that cannot be named.
    pub(crate) fn place_lent(&self, local: LocalId, lent: &Expression) {
        let Some(size) = self
            .place_addresses
            .borrow()
            .places
            .storage
            .get(&local)
            .copied()
        else {
            return;
        };
        let Some(lying) = self.place_address(lent, None) else {
            let mut statements = Vec::new();
            self.reserve_storage(local, size, &mut statements);
            for statement in statements {
                self.push(statement);
            }
            return;
        };
        let wanted = self
            .body
            .get()
            .and_then(|body| body.local(local))
            .map_or_else(|| "lent".to_owned(), |declared| value_case(&declared.name));
        let name = self.temp(&format!("{wanted}Address"));
        self.push(self.js.let_decl(&name, None, Some(lying), true));
        self.place_addresses
            .borrow_mut()
            .storage
            .insert(local, Storage::Reserved(name));
    }

    /// `Ptr.storage(size)`: storage of `size` bytes no other place shares.
    fn reserved(&self, size: u64) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "storage"),
            [self.js.bigint(&size.to_string())],
        )
    }

    /// Where the place `borrow`, a borrow of `place`, is of lies, `within` what it is a part of:
    /// a temporary in the static rustc promotes it to or in a slot of its own, and any other place
    /// where it is, `None` where that cannot be named.
    pub(crate) fn borrowed_address(
        &self,
        borrow: &Expression,
        place: &Expression,
        within: Option<Within>,
    ) -> Option<JsExpression<'a>> {
        if !temporary(place) {
            return self.place_address(place, within);
        }
        if let Some(promoted) = self.promoted_place(borrow.span) {
            return Some(promoted);
        }
        let reserved = self
            .place_addresses
            .borrow()
            .temporaries
            .get(&BorrowSite::of(borrow))
            .cloned();
        Some(match reserved {
            Some(name) => self.js.ident(&name),
            None => self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "storage"),
                [within
                    .and_then(|within| self.within_size(within))
                    .unwrap_or_else(|| self.js.bigint("0"))],
            ),
        })
    }

    /// Where `place` lies, `within` its variable or referent: `None` where it cannot be named.
    pub(crate) fn place_address(
        &self,
        place: &Expression,
        within: Option<Within>,
    ) -> Option<JsExpression<'a>> {
        let (root, part) = place_root(place)?;
        let lying = match self.root_address(&root) {
            Some(lying) => lying,
            None => self.object_referent(&root, within)?,
        };
        if !part {
            return Some(lying);
        }
        let offset = self.within_offset(within?)?;
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "at"),
            [lying, offset],
        ))
    }

    /// Where what the reference `reference` refers to lies: `None` where it cannot be named.
    pub(crate) fn referent_address(&self, reference: &Expression) -> Option<JsExpression<'a>> {
        let reference = without_copy(reference);
        match &reference.kind {
            ExpressionKind::Borrow { place, .. } => {
                self.borrowed_address(reference, place, self.place_within(reference.span))
            }
            _ => self.root_address(&PlaceRoot::Referred(reference)),
        }
    }

    /// Where an object a reference, pointer or box local, or a pin of one, refers to lies, of the
    /// size `within` gives: in the object, which every reference to it reaches and a box that is
    /// no cell is; and what a box local that is a cell holds, in the cell.
    fn object_referent(
        &self,
        root: &PlaceRoot<'_>,
        within: Option<Within>,
    ) -> Option<JsExpression<'a>> {
        let PlaceRoot::Referred(inner) = root else {
            return None;
        };
        // A box's or a pin's `deref` is the value it holds, which lies where the box does.
        if let ExpressionKind::Call { call, arguments } = &without_copy(inner).kind
            && matches!(
                call.item,
                CallItem::TraitMethod {
                    trait_id: TraitId::Std(StdTrait::Deref | StdTrait::DerefMut),
                    ..
                }
            )
            && let [argument] = arguments.as_slice()
            && let ExpressionKind::Borrow { place, .. } = &without_copy(argument).kind
            && matches!(place.ty, Type::Std(StdType::Box | StdType::Pin, _))
        {
            return self.object_referent(&PlaceRoot::Referred(place), within);
        }
        // A pin is the pointer it holds.
        let pointer = match &inner.ty {
            Type::Std(StdType::Pin, held) => held.first()?,
            pointer => pointer,
        };
        let pointee = match pointer {
            Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => pointee.as_ref(),
            Type::Std(StdType::Box, held) => held.first()?,
            _ => return None,
        };
        if !self.celled_box_type(pointer)
            && (self.held_by_value(pointee) || matches!(pointee, Type::TraitObject(_)))
        {
            return None;
        }
        let ExpressionKind::Local(local) = &without_copy(inner).kind else {
            return None;
        };
        // What a box that is a cell holds lies in the cell.
        if self.celled_box_type(pointer) {
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "boxPlace"),
                [self.js.ident(&self.local_name(*local)?)],
            ));
        }
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "objectPlace"),
            [
                self.js.ident(&self.local_name(*local)?),
                self.within_size(within?)?,
            ],
        ))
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
            PlaceRoot::Variable(local) => match addresses.storage.get(local)? {
                Storage::Reserved(name) => Some(self.js.ident(name)),
                Storage::Object(size) => Some(self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "objectPlace"),
                    [
                        self.js.ident(&self.local_name(*local)?),
                        self.js.bigint(&size.to_string()),
                    ],
                )),
            },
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
        within: Option<Within>,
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
        let borrow = without_copy(operand);
        let lying = match &borrow.kind {
            ExpressionKind::Borrow { place, .. } => self.borrowed_address(borrow, place, within),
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

    /// `value`, the object the borrow `borrow` of the part `place` of another gives, placed where
    /// the part lies where the crate reads the addresses of references to its type: an object
    /// otherwise lies where it alone does.
    pub(crate) fn placed_part(
        &self,
        value: JsExpression<'a>,
        borrow: &Expression,
        place: &Expression,
    ) -> JsExpression<'a> {
        let place = without_copy(place);
        if !matches!(place.ty, Type::Adt(..)) || self.held_by_value(&place.ty) {
            return value;
        }
        let Some(within) = self.place_within(borrow.span) else {
            return value;
        };
        let lying = self.place_address(place, Some(within));
        let Some(lying) = lying.filter(|_| self.addressed.own().holds(&place.ty)) else {
            self.unplaced(&place.ty, borrow.span);
            return value;
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "placedPart"),
            [value, lying],
        )
    }
}
