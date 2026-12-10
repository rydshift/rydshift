//! How each function changes its locals, which decides where a Swift variable is needed and a
//! constant is not enough. Rust declares `mut` a local it changes in place, and one only a closure
//! that took it changes, or one only called mutably: a Swift variable is needed where the value is
//! changed in place, and for an object of the runtime's, which changes in place through itself,
//! only where the local is assigned to as itself. A closure that takes a local by value reads its
//! own copy through the local, so what its body changes of it is the copy's. A local the body
//! never names binds no Swift name at all.

use rustc_hash::FxHashMap;
use rydshift_ir::Crate;
use rydshift_ir::backend::Items;
use rydshift_ir::body::Statement;
use rydshift_ir::expression::{Expression, ExpressionKind, PlaceStep};
use rydshift_ir::item::{Code, Function, Item};
use rydshift_ir::symbol::{LocalId, SymbolId};
use rydshift_ir::walk::{visit_expression_shallow, visit_function};

use crate::body::patterns::{binds_in_place, writes_through};
use crate::types::mutable_reference_is_object;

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
}

/// How a function changes its locals.
#[derive(Default)]
pub(crate) struct Changes {
    /// What the whole body does to each local.
    all: Vec<Counts>,
    /// What the bodies of closures that took a local by value do to their copy of it.
    copies: Vec<Counts>,
}

impl Changes {
    fn with_locals(count: usize) -> Self {
        Changes {
            all: vec![Counts::default(); count],
            copies: vec![Counts::default(); count],
        }
    }

    fn update_slot(slots: &mut Vec<Counts>, local: LocalId, update: impl FnOnce(&mut Counts)) {
        if local.0 >= slots.len() {
            slots.resize(local.0.saturating_add(1), Counts::default());
        }
        if let Some(slot) = slots.get_mut(local.0) {
            update(slot);
        }
    }

    fn own(&self, local: LocalId) -> Counts {
        let all = self.all.get(local.0).copied().unwrap_or_default();
        all.without(self.copies.get(local.0).copied().unwrap_or_default())
    }

    fn copy(&self, local: LocalId) -> Counts {
        self.copies.get(local.0).copied().unwrap_or_default()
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
            .get(local.0)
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
pub(crate) fn changed_locals(krate: &Crate, items: &Items) -> FxHashMap<SymbolId, Changes> {
    let mut changes = FxHashMap::default();
    for module in &krate.modules {
        for item in module
            .items
            .iter()
            .filter(|item| items.includes(item.symbol()))
        {
            match item {
                Item::Function(function) => {
                    changes.insert(function.symbol, analyze_function(function));
                }
                Item::Impl(implementation) => {
                    for function in &implementation.functions {
                        changes.insert(function.symbol, analyze_function(function));
                    }
                }
                Item::Trait(trait_item) => {
                    for function in trait_item
                        .methods
                        .iter()
                        .filter_map(|method| method.default.as_ref())
                    {
                        changes.insert(function.symbol, analyze_function(function));
                    }
                }
                Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => {}
            }
        }
    }
    changes
}

fn analyze_function(function: &Function) -> Changes {
    let locals_len = match &function.code {
        Code::Body { body, .. } => body.locals.len(),
        Code::Island(island) => island
            .proxied
            .as_ref()
            .map_or(0, |proxied| proxied.body.locals.len()),
        Code::Declared { .. } => 0,
    };
    let mut found = Changes::with_locals(locals_len);
    let writing = writing(function);
    let mut capture_depth = vec![0usize; locals_len];
    match &function.code {
        Code::Body { body, .. } => {
            walk_body(
                &body.value,
                &writing,
                &mut capture_depth,
                &mut found.all,
                &mut found.copies,
            );
        }
        Code::Island(island) => {
            if let Some(proxied) = &island.proxied {
                walk_body(
                    &proxied.body.value,
                    &writing,
                    &mut capture_depth,
                    &mut found.all,
                    &mut found.copies,
                );
                for method in &proxied.methods {
                    walk_body(
                        &method.call,
                        &writing,
                        &mut capture_depth,
                        &mut found.all,
                        &mut found.copies,
                    );
                }
            }
        }
        Code::Declared { .. } => {
            visit_function(function, &mut |expression| {
                note(
                    &expression.kind,
                    &writing,
                    &capture_depth,
                    &mut found.all,
                    &mut found.copies,
                );
            });
        }
    }
    found
}

fn walk_body(
    expression: &Expression,
    writing: &[bool],
    capture_depth: &mut Vec<usize>,
    all: &mut Vec<Counts>,
    copies: &mut Vec<Counts>,
) {
    visit_expression_shallow(expression, &mut |expr| {
        if let ExpressionKind::Closure { captures, body, .. } = &expr.kind {
            for capture in captures {
                if capture.local.0 >= capture_depth.len() {
                    capture_depth.resize(capture.local.0.saturating_add(1), 0);
                }
                if let Some(depth) = capture_depth.get_mut(capture.local.0) {
                    *depth = depth.saturating_add(1);
                }
            }
            walk_body(body, writing, capture_depth, all, copies);
            for capture in captures {
                if let Some(depth) = capture_depth.get_mut(capture.local.0) {
                    *depth = depth.saturating_sub(1);
                }
            }
        }
        note(&expr.kind, writing, capture_depth, all, copies);
    });
}

/// The locals of `function` that bind a place to write it.
fn writing(function: &Function) -> Vec<bool> {
    let body = match &function.code {
        Code::Body { body, .. } => Some(body.as_ref()),
        Code::Island(island) => island.proxied.as_ref().map(|proxied| &proxied.body),
        Code::Declared { .. } => None,
    };
    let Some(body) = body else {
        return Vec::new();
    };
    body.locals
        .iter()
        .map(|declared| writes_through(&declared.ty))
        .collect()
}

fn bump(
    local: LocalId,
    capture_depth: &[usize],
    all: &mut Vec<Counts>,
    copies: &mut Vec<Counts>,
    update: impl Fn(&mut Counts),
) {
    Changes::update_slot(all, local, &update);
    if capture_depth.get(local.0).copied().unwrap_or(0) > 0 {
        Changes::update_slot(copies, local, update);
    }
}

/// A mutable borrow of the local `place` is a part of.
fn borrow(
    place: &Expression,
    capture_depth: &[usize],
    all: &mut Vec<Counts>,
    copies: &mut Vec<Counts>,
) {
    if let Some(local) = root(place) {
        bump(local, capture_depth, all, copies, |entry| {
            entry.borrowed = entry.borrowed.saturating_add(1);
        });
    }
}

/// What `kind` does to the locals.
fn note(
    kind: &ExpressionKind,
    writing: &[bool],
    capture_depth: &[usize],
    all: &mut Vec<Counts>,
    copies: &mut Vec<Counts>,
) {
    let writes = |local: LocalId| writing.get(local.0).copied().unwrap_or(false);
    if let ExpressionKind::Local(local) = kind {
        bump(*local, capture_depth, all, copies, |entry| {
            entry.mentioned = entry.mentioned.saturating_add(1);
        });
    }
    if let ExpressionKind::Assign { target, .. } | ExpressionKind::AssignOp { target, .. } = kind {
        if let ExpressionKind::Local(local) = target.kind {
            bump(local, capture_depth, all, copies, |entry| {
                entry.assigned = entry.assigned.saturating_add(1);
            });
        }
        if let Some(local) = root(target) {
            bump(local, capture_depth, all, copies, |entry| {
                entry.written = entry.written.saturating_add(1);
            });
        }
    }
    // A `&mut` of an object of the runtime's is the object, which changes through itself and
    // leaves the place it is in as it was.
    if let ExpressionKind::Borrow {
        mutable: true,
        place,
    } = kind
        && !mutable_reference_is_object(&place.ty)
        && let Some(local) = root(place)
    {
        bump(local, capture_depth, all, copies, |entry| {
            entry.borrowed = entry.borrowed.saturating_add(1);
        });
    }
    // A pattern that binds a part of a place by mutable reference borrows the place so.
    if let ExpressionKind::Match { scrutinee, arms } = kind
        && arms.iter().any(|arm| binds_in_place(&arm.pattern, &writes))
    {
        borrow(scrutinee, capture_depth, all, copies);
    }
    if let ExpressionKind::Let { scrutinee, pattern } = kind
        && binds_in_place(pattern, &writes)
    {
        borrow(scrutinee, capture_depth, all, copies);
    }
    if let ExpressionKind::Block(block) = kind {
        for statement in &block.statements {
            if let Statement::Let {
                pattern,
                initializer: Some(initializer),
                ..
            } = statement
                && binds_in_place(pattern, &writes)
            {
                borrow(initializer, capture_depth, all, copies);
            }
        }
    }
    if let ExpressionKind::CallValue { callee, .. } = kind
        && let ExpressionKind::Borrow {
            mutable: true,
            place,
        } = &callee.kind
        && let Some(local) = root(place)
    {
        bump(local, capture_depth, all, copies, |entry| {
            entry.called = entry.called.saturating_add(1);
        });
    }
}
