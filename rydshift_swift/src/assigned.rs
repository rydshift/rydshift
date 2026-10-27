//! How each function changes its locals, which decides where a Swift variable is needed and a
//! constant is not enough. Rust declares `mut` a local it changes in place, and one only a closure
//! that took it changes, or one only called mutably: a Swift variable is needed where the value is
//! changed in place, and for an object of the runtime's, which changes in place through itself,
//! only where the local is assigned to as itself. A closure that takes a local by value reads its
//! own copy through the local, so what its body changes of it is the copy's. A local the body
//! never names binds no Swift name at all.

use std::collections::BTreeMap;

use rydshift_ir::Crate;
use rydshift_ir::expression::{Expression, ExpressionKind, PlaceStep};
use rydshift_ir::item::{Function, Item};
use rydshift_ir::symbol::{LocalId, SymbolId};
use rydshift_ir::walk::{expression_tree, function_expressions};

use crate::types::changed_in_place;

/// What a body does to one local.
#[derive(Clone, Copy, Default)]
struct Counts {
    /// Assignments to it as itself.
    assigned: usize,
    /// Assignments to it as itself or through a part.
    written: usize,
    /// Mutable borrows of it.
    borrowed: usize,
    /// Mutable borrows of it to call it.
    called: usize,
    /// Expressions that name it, however they use it.
    mentioned: usize,
}

impl Counts {
    fn changed(self) -> bool {
        self.written > 0 || self.borrowed > self.called
    }

    fn without(self, other: Counts) -> Counts {
        Counts {
            assigned: self.assigned.saturating_sub(other.assigned),
            written: self.written.saturating_sub(other.written),
            borrowed: self.borrowed.saturating_sub(other.borrowed),
            called: self.called.saturating_sub(other.called),
            mentioned: self.mentioned.saturating_sub(other.mentioned),
        }
    }

    fn with(self, other: Counts) -> Counts {
        Counts {
            assigned: self.assigned.saturating_add(other.assigned),
            written: self.written.saturating_add(other.written),
            borrowed: self.borrowed.saturating_add(other.borrowed),
            called: self.called.saturating_add(other.called),
            mentioned: self.mentioned.saturating_add(other.mentioned),
        }
    }
}

/// How a function changes its locals.
#[derive(Default)]
pub(crate) struct Changes {
    /// What the whole body does to each local.
    all: BTreeMap<LocalId, Counts>,
    /// What the bodies of closures that took a local by value do to their copy of it.
    copies: BTreeMap<LocalId, Counts>,
}

impl Changes {
    fn own(&self, local: LocalId) -> Counts {
        let all = self.all.get(&local).copied().unwrap_or_default();
        all.without(self.copies.get(&local).copied().unwrap_or_default())
    }

    fn copy(&self, local: LocalId) -> Counts {
        self.copies.get(&local).copied().unwrap_or_default()
    }

    /// Whether `local` is assigned to as itself.
    pub(crate) fn assigned(&self, local: LocalId) -> bool {
        self.own(local).assigned > 0
    }

    /// Whether `local`'s value is changed in place.
    pub(crate) fn changed(&self, local: LocalId) -> bool {
        self.own(local).changed()
    }

    /// Whether anything in the body names `local`, which is otherwise only bound.
    pub(crate) fn mentioned(&self, local: LocalId) -> bool {
        self.all
            .get(&local)
            .is_some_and(|counts| counts.mentioned > 0)
    }

    /// Whether a closure's copy of `local` is assigned to as itself.
    pub(crate) fn copy_assigned(&self, local: LocalId) -> bool {
        self.copy(local).assigned > 0
    }

    /// Whether a closure's copy of `local` is changed in place.
    pub(crate) fn copy_changed(&self, local: LocalId) -> bool {
        self.copy(local).changed()
    }
}

/// The local `place` is a part of, where no dereference stands between them.
fn root(place: &Expression) -> Option<LocalId> {
    match place.place_step()? {
        PlaceStep::Local(local) => Some(local),
        PlaceStep::Field(base) | PlaceStep::StdField(base) | PlaceStep::Copy(base) => root(base),
        PlaceStep::Index { base, .. } => root(base),
        PlaceStep::Deref(_) => None,
    }
}

/// How each function of `krate` changes its locals, by the function.
pub(crate) fn changed_locals(krate: &mut Crate) -> BTreeMap<SymbolId, Changes> {
    let mut changes = BTreeMap::new();
    for module in &mut krate.modules {
        for item in &mut module.items {
            let functions: Vec<&mut Function> = match item {
                Item::Function(function) => vec![function],
                Item::Impl(implementation) => implementation.functions.iter_mut().collect(),
                Item::Trait(trait_item) => trait_item
                    .methods
                    .iter_mut()
                    .filter_map(|method| method.default.as_mut())
                    .collect(),
                Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => Vec::new(),
            };
            for function in functions {
                let mut found = Changes::default();
                function_expressions(function, &mut |expression: &mut Expression| {
                    note(&expression.kind, &mut found.all);
                    copies(expression, &mut found.copies);
                });
                changes.insert(function.symbol, found);
            }
        }
    }
    changes
}

/// What the body of `expression`, where it is a closure, does to its copy of each local it takes
/// by value.
fn copies(expression: &mut Expression, copies: &mut BTreeMap<LocalId, Counts>) {
    let ExpressionKind::Closure { captures, body, .. } = &mut expression.kind else {
        return;
    };
    let mut inside = BTreeMap::new();
    expression_tree(body, &mut |inner: &mut Expression| {
        note(&inner.kind, &mut inside)
    });
    for capture in captures.iter() {
        let counts = inside.get(&capture.local).copied().unwrap_or_default();
        let copy = copies.entry(capture.local).or_default();
        *copy = copy.with(counts);
    }
}

/// What `kind` does to the locals.
fn note(kind: &ExpressionKind, counts: &mut BTreeMap<LocalId, Counts>) {
    if let ExpressionKind::Local(local) = kind {
        let entry = counts.entry(*local).or_default();
        entry.mentioned = entry.mentioned.saturating_add(1);
    }
    if let ExpressionKind::Assign { target, .. } | ExpressionKind::AssignOp { target, .. } = kind {
        if let ExpressionKind::Local(local) = target.kind {
            let entry = counts.entry(local).or_default();
            entry.assigned = entry.assigned.saturating_add(1);
        }
        if let Some(local) = root(target) {
            let entry = counts.entry(local).or_default();
            entry.written = entry.written.saturating_add(1);
        }
    }
    // A `&mut` of an object of the runtime's is the object, which changes through itself and
    // leaves the place it is in as it was.
    if let ExpressionKind::Borrow {
        mutable: true,
        place,
    } = kind
        && !changed_in_place(&place.ty)
        && let Some(local) = root(place)
    {
        let entry = counts.entry(local).or_default();
        entry.borrowed = entry.borrowed.saturating_add(1);
    }
    if let ExpressionKind::CallValue { callee, .. } = kind
        && let ExpressionKind::Borrow {
            mutable: true,
            place,
        } = &callee.kind
        && let Some(local) = root(place)
    {
        let entry = counts.entry(local).or_default();
        entry.called = entry.called.saturating_add(1);
    }
}
