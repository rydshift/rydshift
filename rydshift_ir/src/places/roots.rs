//! What a place a pointer is made of is reached through, and what of a body that needs.

use std::collections::{BTreeMap, BTreeSet};

use crate::body::{Block, Body, Statement};
use crate::coercion::CoercionKind;
use crate::expression::{Expression, ExpressionKind};
use crate::pattern::Pattern;
use crate::std_item::StdType;
use crate::symbol::LocalId;
use crate::types::Type;
use crate::walk_ref::visit_expression;

/// What a place is reached through: a variable, or what a reference or pointer refers to.
pub enum PlaceRoot<'ir> {
    Variable(LocalId),
    Referred(&'ir Expression),
}

/// `expression` without the copies around it.
fn uncopied(expression: &Expression) -> &Expression {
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

/// What `place` is a part of through fields alone, and whether it is a part of it.
pub fn place_root(place: &Expression) -> Option<(PlaceRoot<'_>, bool)> {
    let mut place = uncopied(place);
    let mut part = false;
    loop {
        match &place.kind {
            ExpressionKind::Field { base, .. } | ExpressionKind::TupleField { base, .. } => {
                part = true;
                place = uncopied(base);
            }
            ExpressionKind::Local(local) => return Some((PlaceRoot::Variable(*local), part)),
            // What a borrow of a whole variable refers to, as `&*&variable`, is the variable.
            ExpressionKind::Deref(inner) => {
                let ExpressionKind::Borrow {
                    place: borrowed, ..
                } = &uncopied(inner).kind
                else {
                    return Some((PlaceRoot::Referred(inner), part));
                };
                return match place_root(borrowed)? {
                    (root, false) => Some((root, part)),
                    (_, true) => None,
                };
            }
            _ => return None,
        }
    }
}

/// The reference local `inner` is, where a place is reached through one.
pub fn referring_local(inner: &Expression) -> Option<LocalId> {
    match &uncopied(inner).kind {
        ExpressionKind::Local(local) if matches!(inner.ty, Type::Reference { .. }) => Some(*local),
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
        (PlaceRoot::Referred(_), _) => None,
    }
}

/// The reference local the place a borrow `reference` is of is reached through, if any.
fn borrowed_through(reference: &Expression) -> Option<LocalId> {
    let ExpressionKind::Borrow { place, .. } = &uncopied(reference).kind else {
        return referring_local(reference);
    };
    match place_root(place)? {
        (PlaceRoot::Referred(inner), _) => referring_local(inner),
        (PlaceRoot::Variable(_), _) => None,
    }
}

/// The variables of a body that pointers or trait objects are made of places of, each with the
/// size of its storage, and the reference locals they are made through.
#[derive(Default)]
pub struct AddressedPlaces {
    pub storage: BTreeMap<LocalId, u64>,
    pub referring: BTreeSet<LocalId>,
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
        let mut temporaries: BTreeMap<BorrowSite, u64> = BTreeMap::new();
        let mut initialized: Vec<(LocalId, Option<LocalId>, Option<LocalId>)> = Vec::new();
        visit_expression(&body.value, &mut |expression| match &expression.kind {
            ExpressionKind::Borrow { mutable, place }
                if if *mutable {
                    addressed_mutably(&place.ty)
                } else {
                    addressed(&place.ty)
                } =>
            {
                let size = body.borrow_within(expression.span).map_or(0, |within| within.size);
                if temporary(place) {
                    let held = temporaries.entry(BorrowSite::of(expression)).or_insert(0);
                    *held = (*held).max(size);
                } else if let Some(local) = borrowed_variable(expression) {
                    let held = storage.entry(local).or_insert(0);
                    *held = (*held).max(size);
                } else if let Some(local) = borrowed_through(expression) {
                    referring.insert(local);
                }
            }
            ExpressionKind::Coerce { kind, operand } => {
                let size = match kind {
                    CoercionKind::ReferencePointer { within, .. } => {
                        within.map_or(0, |within| within.size)
                    }
                    CoercionKind::TraitObject { .. } => 0,
                    _ => return,
                };
                if let Some(local) = borrowed_variable(operand) {
                    let held = storage.entry(local).or_insert(0);
                    *held = (*held).max(size);
                } else if let Some(local) = borrowed_through(operand) {
                    referring.insert(local);
                }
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
        AddressedPlaces { storage, referring }
    }
}
