//! Where a place a raw pointer is made of lies, which the pointer keeps as its address where
//! Swift holds what it points at by value: in storage the runtime reserves for each variable of
//! the body a pointer or a trait object is made of a place of, at the offset rustc lays the
//! place out at, in the storage a pointer it is read through keeps, or in that of the place a
//! reference local of the body was made of (`rydshift_ir::places`).

mod lasting;
mod machine;
mod temporary_parts;

use std::collections::{BTreeMap, BTreeSet, HashSet};

use rydshift_ir::body::Body;
use rydshift_ir::call::CallItem;
use rydshift_ir::coercion::PlaceWithin;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{
    AddressedPlaces, BorrowSite, Keeping, PlaceRoot, box_local, dereferenced_calls, guard_local,
    place_root, pointer_local, reborrowed, referring_local, scoped_value, temporary,
};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::Lowering;
use super::addressed_references::bound::optional_place;
use super::names::Names;
use super::references::without_copy;
use super::within::Within;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};
use crate::types::Addressing;

pub(crate) const UNPLACED: &str = "rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name, in a crate that reads the address of a pointer to what it points at";

/// The storage a body reserves for its variables that pointers are made of places of, and the
/// reference locals whose places it keeps where they lie.
#[derive(Default)]
pub(crate) struct PlaceAddresses {
    /// Each variable's storage: its name and its size in bytes.
    storage: BTreeMap<LocalId, (String, u64)>,
    /// The storage of each temporary a borrow is made of, as the variables', in the order the
    /// body makes them.
    temporaries: Vec<(BorrowSite, (String, u64))>,
    /// The reference locals a pointer or a trait object is made of what they refer to through.
    referring: BTreeSet<LocalId>,
    /// The locals closures read the parts they borrow shared through, which lie where the parts
    /// do and are placed where each closure is made.
    lent: BTreeSet<LocalId>,
    /// Each of those whose place is known, by the name of where it lies.
    known: BTreeMap<LocalId, String>,
    /// Whether the body's statements begin with the storage, which a body lowered as a function
    /// declares and one lowered elsewhere does not.
    declared: bool,
    /// The calls whose reference is only read or written through where it is given.
    dereferenced: HashSet<SpanId>,
    /// The async body being lowered, whose steps reach none of the function's storage.
    machine: Option<Box<machine::MachinePlaces>>,
}

/// Whether a reference to a pointee keeps the place of what it refers to.
pub(crate) type Keeps<'keeps> = &'keeps dyn Fn(&rydshift_ir::types::Type) -> bool;

impl PlaceAddresses {
    /// What `body` reserves storage for and keeps the places of, named among `names`.
    /// `addressed` and `addressed_mutably` say what a shared and a mutable reference keep the
    /// place of (`places::Addressed`).
    pub(crate) fn of(
        body: &Body,
        names: &mut Names,
        (addressed, addressed_mutably): (Keeps<'_>, Keeps<'_>),
    ) -> Self {
        let AddressedPlaces {
            storage,
            referring,
            temporaries,
            lent,
        } = AddressedPlaces::of(body, addressed, addressed_mutably);
        let storage = storage
            .into_iter()
            .map(|(local, size)| {
                let wanted = body
                    .local(local)
                    .map_or("place", |declared| declared.name.as_str());
                (local, (names.fresh(&format!("{wanted}Address")), size))
            })
            .collect();
        let temporaries = temporaries
            .into_iter()
            .map(|(site, size)| (site, (names.fresh("temporaryAddress"), size)))
            .collect();
        PlaceAddresses {
            storage,
            temporaries,
            referring,
            lent,
            known: BTreeMap::new(),
            declared: false,
            dereferenced: dereferenced_calls(body),
            machine: None,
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
        let lent = &self.place_addresses.lent;
        self.place_addresses
            .storage
            .iter()
            .filter(|(local, _)| !lent.contains(local))
            .map(|(_, named)| named)
            .chain(
                self.place_addresses
                    .temporaries
                    .iter()
                    .map(|(_, named)| named),
            )
            .map(|(name, size)| Statement::Let {
                name: name.clone(),
                ty: None,
                value: Some(raw("storage").call(vec![unsigned(*size)])),
            })
            .collect()
    }

    /// Declares where `local`, the local a closure reads `lent`, a part of a local it borrows
    /// shared, through, lies: where that part does, or storage of its own where Swift cannot name
    /// that.
    pub(crate) fn place_lent(
        &mut self,
        local: LocalId,
        lent: &'ir Expression,
        out: &mut Vec<Statement>,
    ) {
        if !self.place_addresses.declared && self.place_addresses.machine.is_none() {
            return;
        }
        let Some((name, size)) = self.place_addresses.storage.get(&local).cloned() else {
            return;
        };
        let lying = self
            .place_address(lent, None)
            .unwrap_or_else(|| raw("storage").call(vec![unsigned(size)]));
        self.state_storage(&name);
        out.push(Statement::Let {
            name,
            ty: Some(optional_place()),
            value: Some(lying),
        });
    }

    /// Where `place` lies, `within` its variable or referent: `None` where Swift cannot name it.
    pub(crate) fn place_address(
        &self,
        place: &'ir Expression,
        within: Option<Within>,
    ) -> Option<SwiftExpression> {
        let (root, part) = place_root(place)?;
        let lying = self.root_address(&root)?;
        if !part {
            return Some(lying);
        }
        Some(raw("at").call(vec![lying, self.within_offset(within?)?]))
    }

    /// Where the place `place` the borrow `borrow` is made of lies, `within` its variable or
    /// referent. A temporary lies in the storage the body keeps for the borrow, the same for each
    /// time it is made, as rustc's slot for it is; or, in a body that keeps none, in storage that
    /// lives as long as what refers to it. `None` where Swift cannot name it.
    pub(crate) fn borrowed_address(
        &self,
        borrow: &'ir Expression,
        place: &'ir Expression,
        within: Option<Within>,
    ) -> Option<SwiftExpression> {
        if !temporary(place) {
            return self
                .temporary_part_address(borrow, place, within)
                .or_else(|| self.place_address(place, within));
        }
        if let Some(size) = self.body.promoted(borrow.span) {
            return Some(self.module.promoted_place(borrow.span, size));
        }
        if let Some((_, (name, size))) = self
            .place_addresses
            .temporaries
            .iter()
            .find(|(site, _)| *site == BorrowSite::of(borrow))
            && let Some(reached) = self.reached_storage(None, name, *size)
        {
            return Some(reached);
        }
        let size = match within {
            Some(within) => self.within_size(within)?,
            None => unsigned(0),
        };
        Some(raw("storage").call(vec![size]))
    }

    /// Where what the reference `reference` refers to lies: `None` where Swift cannot name it.
    pub(crate) fn referent_address(&self, reference: &'ir Expression) -> Option<SwiftExpression> {
        let reference = reborrowed(without_copy(reference));
        match &reference.kind {
            ExpressionKind::Borrow { place, .. } => {
                self.borrowed_address(reference, place, self.place_within(reference.span))
            }
            _ => self.root_address(&PlaceRoot::Referred(reference)),
        }
    }

    /// `name` holds where what `local` refers to lies.
    pub(crate) fn know_place(&mut self, local: LocalId, name: String) {
        self.place_addresses.known.insert(local, name);
    }

    pub(crate) fn root_address(&self, root: &PlaceRoot<'ir>) -> Option<SwiftExpression> {
        if !self.place_addresses.declared && self.place_addresses.machine.is_none() {
            return None;
        }
        // An async body holds a variable it borrows as the `MutRef` of it.
        let held = |local: LocalId| {
            let name = self.locals.get(&local)?;
            let held = SwiftExpression::name(name);
            Some(if self.lent_locals.contains(name) {
                held.member("value")
            } else {
                held
            })
        };
        match root {
            PlaceRoot::Variable(local) => {
                let (name, size) = self.place_addresses.storage.get(local)?;
                self.reached_storage(Some(*local), name, *size)
            }
            // An element of a slice is placed as its index is.
            PlaceRoot::Element(_) => None,
            PlaceRoot::Referred(inner) => {
                if let Some(lying) = self.static_address(inner) {
                    return Some(lying);
                }
                // A reference local that keeps the place it was made of says where it lies.
                if let Some(local) = referring_local(inner)
                    && self.holds_addressed_local(local)
                    && let Type::Reference { pointee, .. } = &inner.ty
                {
                    return self.addressed_place(local, pointee, inner.span);
                }
                if let Some(local) = pointer_local(inner) {
                    return Some(raw("placeAddress").call(vec![held(local)?]));
                }
                // A `MutRef` of a place the crate reads the addresses of keeps where it lies.
                if let Some(local) = referring_local(inner)
                    && let Type::Reference {
                        mutable: true,
                        pointee,
                    } = &inner.ty
                    && self.module.addressed_pointee(pointee)
                    && !self.inout_place(local)
                {
                    return Some(raw("placeAddress").call(vec![held(local)?]));
                }
                // What a box holds lies where the box keeps it, which its `{:p}` writes.
                if let Some(local) = box_local(inner) {
                    return Some(raw("placeAddress").call_labelled("ofBox", held(local)?));
                }
                // So does that of a box a reference local refers to, the box being an object.
                if matches!(inner.ty, Type::Std(StdType::Box, _))
                    && let ExpressionKind::Deref(reference) = &without_copy(inner).kind
                    && let ExpressionKind::Local(local) = &without_copy(reference).kind
                {
                    let boxed = held(*local)?;
                    let boxed = if self.module.addressed_reference(&reference.ty) {
                        boxed.member("value")
                    } else {
                        boxed
                    };
                    return Some(raw("placeAddress").call_labelled("ofBox", boxed));
                }
                // One of a value not addressed yet was borrowed with no place.
                if let Some(local) = guard_local(inner)
                    && let Type::Reference { pointee, .. } = &inner.ty
                    && self.module.addressed_pointee(pointee)
                {
                    return Some(raw("placeAddress").call_labelled("ofGuard", held(local)?));
                }
                self.known_place(referring_local(inner)?)
            }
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
            ty: Some(optional_place()),
            value: Some(lying),
        });
        self.place_addresses.known.insert(local, name);
    }

    /// The pointer `operand`, a reference to other than the unit, is made, which keeps where the place
    /// lies, `within` what it is a part of, where Swift holds what it points at by value.
    pub(super) fn valued_pointer(
        &mut self,
        operand: &'ir Expression,
        within: Option<PlaceWithin>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // An addressed reference's `MutRef` is the pointer, which keeps where its place lies.
        if self.module.held_reference(&operand.ty) {
            return self.addressed(operand, Keeping::Elsewhere, out);
        }
        let borrow = without_copy(operand);
        if let ExpressionKind::Borrow { place, .. } = &borrow.kind
            && self.module.pointer_addressing(&place.ty) == Some(Addressing::Valued)
            && let Some(placed) = self
                .placed_guarded_part(borrow, place, out)
                .or_else(|| self.placed_place(place, out))
        {
            return placed;
        }
        let made = self.unplaced_pointer(operand, span, out)?;
        // What a leaked box held keeps the place the leak gave its reference, in the box.
        if let ExpressionKind::Call { call, .. } = &borrow.kind
            && matches!(call.item, CallItem::Std(StdItem::Vec(VecFunction::BoxLeak)))
        {
            return Some(made);
        }
        let within = self.laid_or_handed(within, without_copy(operand).span);
        let Type::Reference { pointee, .. } = &operand.ty else {
            return Some(made);
        };
        if self.module.pointer_addressing(pointee) != Some(Addressing::Valued) {
            return Some(made);
        }
        let lying = match &borrow.kind {
            ExpressionKind::Borrow { place, .. } => self.borrowed_address(borrow, place, within),
            _ => self.referent_address(operand),
        };
        let Some(lying) = lying else {
            self.unplaced(pointee, span);
            return Some(made);
        };
        Some(made.member("placed").call_labelled("at", lying))
    }

    /// `borrow`, `&mut place`, made `made`: where the crate reads the addresses of references to
    /// what it refers to, the `MutRef` keeps where its place lies, and a reborrow of a `&mut`
    /// keeps what that reference keeps.
    pub(crate) fn placed_mutable_borrow(
        &mut self,
        made: SwiftExpression,
        borrow: &'ir Expression,
        place: &'ir Expression,
    ) -> SwiftExpression {
        let Type::Reference {
            mutable: true,
            pointee,
        } = &borrow.ty
        else {
            return made;
        };
        if !self.module.addressed_pointee(pointee) {
            return made;
        }
        if let ExpressionKind::Deref(inner) = &without_copy(place).kind
            && matches!(inner.ty, Type::Reference { mutable: true, .. })
        {
            return made;
        }
        let within = self.place_within(borrow.span);
        match self.borrowed_address(borrow, place, within) {
            Some(lying) => made.member("placed").call_labelled("at", lying),
            None => {
                self.reached_through(place, pointee);
                self.unplaced(pointee, borrow.span);
                made
            }
        }
    }

    /// Refuses, at `span`, each `&mut` to a value the crate reads the addresses of that the call
    /// of `item` gives without being handed it, as no borrow placed it: a function generated
    /// with the crate's code gives what its body placed, where its result is generic over no parameter.
    pub(crate) fn unplaced_given(
        &self,
        item: &CallItem,
        output: &Type,
        arguments: &[Expression],
        span: SpanId,
    ) {
        let context = self.module.context;
        let callee = match item {
            CallItem::Function(symbol) if context.addressed.alike(symbol.krate) => {
                context.index.function(*symbol).map(|(_, callee)| callee)
            }
            _ => None,
        };
        // A leaked box lends its value where the box keeps it (`leaked_box`).
        if callee.is_some_and(|callee| !callee.output.mentions_parameters())
            || matches!(item, CallItem::Std(StdItem::Vec(VecFunction::BoxLeak)))
        {
            return;
        }
        let mut given = Vec::new();
        output.mutable_pointees(&mut given);
        given.retain(|pointee| self.module.addressed_pointee(pointee));
        // A getter of the standard library's places what it lends where the driver lays out
        // what it gets from, as it does what it gives shared.
        if given.is_empty() || self.placed_getter(span) {
            return;
        }
        let mut handed = Vec::new();
        for argument in arguments {
            argument.ty.mutable_pointees(&mut handed);
        }
        // A reference only written or read through where it is given has no address anything reads.
        let through = match output {
            Type::Reference { pointee, .. }
                if self.place_addresses.dereferenced.contains(&span) =>
            {
                Some(pointee.as_ref())
            }
            _ => None,
        };
        given.retain(|pointee| !handed.contains(pointee) && through != Some(pointee));
        if given.is_empty() {
            return;
        }
        // A function of the crate's gives what its body placed where it keeps the places of what
        // its result is generic over, and refuses it there otherwise: those are what is refused.
        if let Some(callee) = callee {
            let mut declared = Vec::new();
            callee.output.mutable_pointees(&mut declared);
            for pointee in declared {
                if !self.module.addressed_pointee(&pointee) {
                    self.unplaced(&pointee, span);
                }
            }
            return;
        }
        for pointee in given {
            self.unplaced(&pointee, span);
        }
    }

    /// Records that a pointer to `pointee` was made at `span` of a place Swift cannot name.
    pub(crate) fn unplaced(&self, pointee: &Type, span: SpanId) {
        if let Some(item) = self.yielding {
            self.taint_addressed(item);
            return;
        }
        self.module
            .context
            .addresses
            .borrow_mut()
            .unplaced(pointee.clone(), span);
    }
}
