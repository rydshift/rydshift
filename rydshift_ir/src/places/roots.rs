//! What a place a pointer is made of is reached through, and what of a body that needs.

use std::collections::{BTreeMap, BTreeSet};

use super::bound::{BoundRoot, bound_parts, bound_root, matches_of};
use super::ranged::sliced_array;
use crate::body::{Block, Body, Statement};
use crate::call::{Call, CallItem, TraitId};
use crate::coercion::CoercionKind;
use crate::expression::{Expression, ExpressionKind};
use crate::pattern::Pattern;
use crate::std_item::future::FutureFunction;
use crate::std_item::item::StdItem;
use crate::std_item::{StdTrait, StdType};
use crate::symbol::LocalId;
use crate::types::Type;
use crate::walk_ref::visit_expression;

/// What a place is reached through: a variable, what a reference or pointer refers to, or the
/// element of a slice an index reads.
pub enum PlaceRoot<'ir> {
    Variable(LocalId),
    Referred(&'ir Expression),
    Element(&'ir Expression),
}

/// `expression` without the copies around it.
pub(super) fn uncopied(expression: &Expression) -> &Expression {
    match &expression.kind {
        ExpressionKind::Copy { operand, .. } => uncopied(operand),
        _ => expression,
    }
}

/// The value of `initializer` its scopes wrap, and blocks of nothing else, if they do.
pub fn scoped_value(initializer: &Expression) -> &Expression {
    match &initializer.kind {
        ExpressionKind::Scope { value, .. } => scoped_value(value),
        ExpressionKind::Block(Block {
            statements,
            tail: Some(tail),
        }) if statements.is_empty() => scoped_value(tail),
        _ => initializer,
    }
}

/// What `place` is a part of through fields and elements of arrays, and whether it is a part of
/// it.
pub fn place_root(place: &Expression) -> Option<(PlaceRoot<'_>, bool)> {
    let mut place = uncopied(place);
    let mut part = false;
    loop {
        match &place.kind {
            ExpressionKind::Field { base, .. } | ExpressionKind::TupleField { base, .. } => {
                part = true;
                place = uncopied(base);
            }
            ExpressionKind::Index { base, .. } if matches!(base.ty, Type::Array { .. }) => {
                part = true;
                place = uncopied(base);
            }
            ExpressionKind::Index { base, .. } if matches!(base.ty, Type::Slice(_)) => {
                return Some((PlaceRoot::Element(place), part));
            }
            ExpressionKind::Local(local) => return Some((PlaceRoot::Variable(*local), part)),
            // What a borrow of a place refers to, as the reborrow `&*&variable.field`, is that
            // place, where the driver measures the offset through it.
            ExpressionKind::Deref(inner) => {
                let ExpressionKind::Borrow {
                    place: borrowed, ..
                } = &uncopied(inner).kind
                else {
                    return Some((PlaceRoot::Referred(inner), part));
                };
                let (root, borrowed_part) = place_root(borrowed)?;
                return Some((root, part || borrowed_part));
            }
            _ => return None,
        }
    }
}

/// What the part `place` is of is held as: what the reference it is reached through refers to, or
/// the element of a slice. `None` for a part of a variable, and for what is no part.
pub fn part_holder(place: &Expression) -> Option<&Type> {
    match place_root(place)? {
        (PlaceRoot::Referred(referred), true) => match &referred.ty {
            Type::Reference { pointee, .. } => Some(pointee.as_ref()),
            _ => None,
        },
        (PlaceRoot::Element(element), true) => Some(&element.ty),
        (PlaceRoot::Referred(_) | PlaceRoot::Element(_) | PlaceRoot::Variable(_), _) => None,
    }
}

/// A borrow in a body, by the identity of its expression, which the body keeps where it is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct BorrowSite(usize);

impl BorrowSite {
    pub fn of(borrow: &Expression) -> Self {
        Self(std::ptr::from_ref(borrow).addr())
    }
}

/// The reference a reborrow `&mut *reference` or `&*reference` is made of, as far as they nest:
/// each refers to what the one inside it does.
pub fn reborrowed(reference: &Expression) -> &Expression {
    let borrow = uncopied(reference);
    match &borrow.kind {
        ExpressionKind::Borrow { place, .. }
            if let ExpressionKind::Deref(inner) = &uncopied(place).kind
                && matches!(inner.ty, Type::Reference { .. }) =>
        {
            reborrowed(inner)
        }
        _ => borrow,
    }
}

/// The borrow `reference` is, where it borrows a temporary or a part of one.
pub fn borrowed_temporary(reference: &Expression) -> Option<&Expression> {
    let borrow = uncopied(reference);
    match &borrow.kind {
        ExpressionKind::Borrow { place, .. }
            if temporary(place) || super::temporary_root(place).is_some() =>
        {
            Some(borrow)
        }
        _ => None,
    }
}

/// Whether a borrow of `borrowed` borrows a temporary, a value made for it that no place names,
/// which lies where nothing else does for as long as it lives.
pub fn temporary(borrowed: &Expression) -> bool {
    match &uncopied(borrowed).kind {
        ExpressionKind::Scope { value, .. } => temporary(value),
        // A place expression names a place that is there before the borrow.
        ExpressionKind::Local(_)
        | ExpressionKind::Static(_)
        | ExpressionKind::StaticMut(_)
        | ExpressionKind::Deref(_)
        | ExpressionKind::Index { .. }
        | ExpressionKind::TupleField { .. }
        | ExpressionKind::Field { .. }
        | ExpressionKind::StdField { .. }
        | ExpressionKind::Copy { .. } => false,
        ExpressionKind::Literal(_)
        | ExpressionKind::Computed { .. }
        | ExpressionKind::Item(_)
        | ExpressionKind::Function(_)
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Constant { .. }
        | ExpressionKind::TraitFunction { .. }
        | ExpressionKind::Unary { .. }
        | ExpressionKind::Cast(..)
        | ExpressionKind::Coerce { .. }
        | ExpressionKind::Binary { .. }
        | ExpressionKind::Logical { .. }
        | ExpressionKind::Let { .. }
        | ExpressionKind::Call { .. }
        | ExpressionKind::CallValue { .. }
        | ExpressionKind::Closure { .. }
        | ExpressionKind::Yield(..)
        | ExpressionKind::Try { .. }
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
        | ExpressionKind::Borrow { .. }
        | ExpressionKind::Tuple(_)
        | ExpressionKind::Array(_)
        | ExpressionKind::Repeat { .. }
        | ExpressionKind::Adt { .. }
        | ExpressionKind::StdAdt { .. }
        | ExpressionKind::Range { .. }
        | ExpressionKind::FormatArguments { .. }
        | ExpressionKind::IntegerCrossing { .. } => true,
    }
}

/// The reference local `inner` is, where a place is reached through one.
pub fn referring_local(inner: &Expression) -> Option<LocalId> {
    match &uncopied(inner).kind {
        ExpressionKind::Local(local) if matches!(inner.ty, Type::Reference { .. }) => Some(*local),
        _ => None,
    }
}

/// What holds the box or the pin that `inner`, a call that gives a reference to what it holds,
/// was called on: its `deref`, or what a pin lends of what it pins.
pub fn dereferenced_holder(inner: &Expression) -> Option<&Expression> {
    let ExpressionKind::Call { call, arguments } = &uncopied(inner).kind else {
        return None;
    };
    let lends = matches!(
        call.item,
        CallItem::TraitMethod {
            trait_id: TraitId::Std(StdTrait::Deref | StdTrait::DerefMut),
            ..
        } | CallItem::Std(StdItem::Future(
            FutureFunction::PinAsRef | FutureFunction::PinAsMut
        ))
    );
    let [argument] = arguments.as_slice() else {
        return None;
    };
    if !lends {
        return None;
    }
    let argument = uncopied(argument);
    match &argument.kind {
        ExpressionKind::Borrow { place, .. }
            if matches!(place.ty, Type::Std(StdType::Box | StdType::Pin, _)) =>
        {
            Some(place)
        }
        // `get_ref` of the pin `as_ref` makes of another.
        ExpressionKind::Call { .. } => dereferenced_holder(argument),
        _ => None,
    }
}

/// The box what `call`, of `arguments`, lends to change is held in, where it is the `deref_mut` of
/// one or of a pin of one, or the pin's `as_mut`.
pub fn changed_box<'ir>(call: &Call, arguments: &'ir [Expression]) -> Option<&'ir Type> {
    let changes = matches!(
        call.item,
        CallItem::TraitMethod {
            trait_id: TraitId::Std(StdTrait::DerefMut),
            ..
        } | CallItem::Std(StdItem::Future(FutureFunction::PinAsMut))
    );
    boxed_pointer(arguments.first().filter(|_| changes)?.ty.peel_references())
}

/// The box a value of `ty` is, itself or as the pin of one.
pub fn boxed_pointer(ty: &Type) -> Option<&Type> {
    let pointer = match ty {
        Type::Std(StdType::Pin, pinned) => pinned.first()?,
        pointer => pointer,
    };
    matches!(pointer, Type::Std(StdType::Box, _)).then_some(pointer)
}

/// The local that holds the box, or the pin of one, a place is reached through where `inner` is it
/// or what it is dereferenced as.
pub fn box_local(inner: &Expression) -> Option<LocalId> {
    let holder = dereferenced_holder(inner).unwrap_or(inner);
    match &uncopied(holder).kind {
        ExpressionKind::Local(local) if boxed_pointer(&holder.ty).is_some() => Some(*local),
        _ => None,
    }
}

/// The raw pointer local a place is reached through where `inner` is it, or it read as a reference.
pub fn pointer_local(inner: &Expression) -> Option<LocalId> {
    let inner = uncopied(inner);
    match &inner.kind {
        ExpressionKind::Coerce {
            kind: CoercionKind::PointerReference { .. },
            operand,
        } => pointer_local(operand),
        ExpressionKind::Local(local) if matches!(inner.ty, Type::RawPointer { .. }) => Some(*local),
        _ => None,
    }
}

/// The variable a borrow `reference` is of a place of, if it is one.
fn borrowed_variable(reference: &Expression) -> Option<LocalId> {
    let ExpressionKind::Borrow { place, .. } = &uncopied(reference).kind else {
        return None;
    };
    match place_root(place)? {
        (PlaceRoot::Variable(local), _) => Some(local),
        (PlaceRoot::Referred(_) | PlaceRoot::Element(_), _) => None,
    }
}

/// The reference local the place a borrow `reference` is of is reached through, if any.
fn borrowed_through(reference: &Expression) -> Option<LocalId> {
    let ExpressionKind::Borrow { place, .. } = &uncopied(reference).kind else {
        return referring_local(reference);
    };
    match place_root(place)? {
        (PlaceRoot::Referred(inner), _) => referring_local(inner),
        (PlaceRoot::Variable(_) | PlaceRoot::Element(_), _) => None,
    }
}

/// The variables of a body that pointers or trait objects are made of places of, each with the
/// size of its storage, the reference locals they are made through, and the borrows of
/// temporaries they are made of, each lying in storage of its own as rustc gives it a slot, in
/// the order the body makes them.
#[derive(Default)]
pub struct AddressedPlaces {
    pub storage: BTreeMap<LocalId, u64>,
    pub referring: BTreeSet<LocalId>,
    pub temporaries: Vec<(BorrowSite, u64)>,
    /// The locals closures read the parts of locals they borrow shared through, which lie where
    /// those parts do.
    pub lent: BTreeSet<LocalId>,
}

/// Notes that the temporary the borrow at `site` is of takes `size` bytes.
fn hold_temporary(temporaries: &mut Vec<(BorrowSite, u64)>, site: BorrowSite, size: u64) {
    match temporaries.iter_mut().find(|(held, _)| *held == site) {
        Some((_, held)) => *held = (*held).max(size),
        None => temporaries.push((site, size)),
    }
}

impl AddressedPlaces {
    /// What of `body` pointers and trait objects are made of, the shared borrows of what
    /// `addressed` says a shared reference keeps the place of (`Addressed`), and the mutable
    /// borrows of what `addressed_mutably` says a mutable one does.
    pub fn of(
        body: &Body,
        addressed: &dyn Fn(&Type) -> bool,
        addressed_mutably: &dyn Fn(&Type) -> bool,
    ) -> Self {
        let mut storage: BTreeMap<LocalId, u64> = BTreeMap::new();
        let mut referring = BTreeSet::new();
        let mut temporaries: Vec<(BorrowSite, u64)> = Vec::new();
        let mut initialized: Vec<(LocalId, Option<LocalId>, Option<LocalId>)> = Vec::new();
        let mut lent = BTreeSet::new();
        visit_expression(&body.value, &mut |expression| {
            for (matched, patterns) in matches_of(expression) {
                for (part, pointee, mutable) in bound_parts(body, patterns.into_iter()) {
                    let is_addressed = if mutable {
                        addressed_mutably(pointee)
                    } else {
                        addressed(pointee)
                    };
                    if !is_addressed {
                        continue;
                    }
                    match bound_root(matched, &part) {
                        Some(BoundRoot::Variable(local)) => {
                            let held = storage.entry(local).or_insert(0);
                            *held = (*held).max(part.within.laid_size().unwrap_or(0));
                        }
                        Some(BoundRoot::Referring(local)) => {
                            referring.insert(local);
                        }
                        None => {}
                    }
                }
            }
            // What `reference` refers to lies in storage of `size` bytes at least.
            let mut lie = |reference: &Expression, size: u64| {
                let reference = reborrowed(reference);
                if let Some(borrow) = borrowed_temporary(reference) {
                    hold_temporary(&mut temporaries, BorrowSite::of(borrow), size);
                } else if let Some(local) = borrowed_variable(reference) {
                    let held = storage.entry(local).or_insert(0);
                    *held = (*held).max(size);
                } else if let Some(local) = borrowed_through(reference) {
                    referring.insert(local);
                }
            };
            // A borrow of an array as a slice whose address the crate reads, whole or a range of
            // it, lies where the array does.
            if let Some(array) = sliced_array(expression, addressed) {
                let borrow = reborrowed(array).span;
                let size = body
                    .borrowed_array(borrow)
                    .or_else(|| body.borrow_within(borrow).map(|within| within.size))
                    .unwrap_or(0);
                lie(array, size);
                return;
            }
            match &expression.kind {
                ExpressionKind::Closure { lent: parts, .. } => {
                    lent.extend(parts.iter().map(|part| part.local));
                }
                // A borrow of a pin may be one of the pointer it is, which lies where it does.
                ExpressionKind::Borrow { mutable, place }
                    if std::iter::once(&place.ty)
                        .chain(match &expression.ty {
                            Type::Reference { pointee, .. } => Some(pointee.as_ref()),
                            _ => None,
                        })
                        .any(|ty| {
                            if *mutable {
                                addressed_mutably(ty)
                            } else {
                                addressed(ty)
                            }
                        }) =>
                {
                    let size = body
                        .borrow_within(expression.span)
                        .map(|within| within.size)
                        .or_else(|| body.borrowed_array(expression.span))
                        .unwrap_or(0);
                    lie(expression, size);
                }
                ExpressionKind::Coerce { kind, operand } => {
                    let size = match kind {
                        CoercionKind::ReferencePointer { within, .. } => {
                            within.map_or(0, |within| within.size)
                        }
                        CoercionKind::TraitObject { .. } => 0,
                        _ => return,
                    };
                    lie(operand, size);
                }
                ExpressionKind::Block(block) => {
                    for statement in &block.statements {
                        if let Statement::Let {
                            pattern: Pattern::Binding { local, .. },
                            initializer: Some(initializer),
                            otherwise: None,
                        } = statement
                        {
                            let initializer = scoped_value(initializer);
                            initialized.push((
                                *local,
                                borrowed_variable(initializer),
                                referring_local(initializer),
                            ));
                        }
                    }
                }
                _ => {}
            }
        });
        // A reference local made of a borrow of a variable needs that variable's storage, and one
        // made of another reference local needs that one's place, as far as they chain.
        let mut grown = true;
        while grown {
            grown = false;
            for (local, variable, from) in &initialized {
                if !referring.contains(local) {
                    continue;
                }
                if let Some(variable) = variable
                    && !storage.contains_key(variable)
                {
                    storage.insert(*variable, 0);
                    grown = true;
                }
                if let Some(from) = from {
                    grown |= referring.insert(*from);
                }
            }
        }
        AddressedPlaces {
            storage,
            referring,
            temporaries,
            lent,
        }
    }
}
