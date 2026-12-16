//! Drop glue: what dropping a value runs, as Rust runs it. A struct's or an enum's is its `Drop`
//! impl's `drop`, then the glue of each field of the value's variant in declaration order, which
//! the type's `_drop` runs; a tuple's, an array's and a collection's is each part's, in order.
//! Once one panics, the rest run as the panic unwinds (`drop_each`, and the runtime's `dropAll`).

use rustc_hash::{FxHashMap, FxHashSet};
use rydshift_ir::call::TraitId;
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::SwiftHostType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, Captures, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::drops::glues::drop_glue_parameter;
use crate::generics::callables::callable;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression, Statement, Type as SwiftType};
use crate::types::runtime_future_output;
pub(crate) use each::drop_each;
use glues::HeldGlue;

mod adts;
mod each;
pub(crate) mod glues;
mod kept;
pub(crate) mod projected;
pub(crate) mod released;
mod shared;
mod standard;

/// The member of a type with glue that drops a value of it.
pub(crate) const DROP: &str = "_drop";

/// The member of a value of a struct that keeps its destructor, made where the value was built
/// (`kept.rs`).
pub(crate) const KEPT_DESTRUCTOR: &str = "_destructor";

/// Cached drop-glue query results for one module.
#[derive(Default)]
pub(crate) struct GlueCache {
    pub(super) concrete: FxHashMap<Type, Glue>,
    pub(super) declared: FxHashMap<SymbolId, Glue>,
}

/// What dropping a value of a type runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Glue {
    Nothing,
    Runs,
}

fn is_leaf_no_glue(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Slice(_)
    )
}

impl SwiftCodegen<'_> {
    /// Whether a function value that captures `captures` is the runtime's `Owning`: what owns
    /// a value with glue, or may.
    pub(crate) fn owns(&self, captures: &Captures) -> bool {
        match captures {
            Captures::None | Captures::Pointer => false,
            Captures::Owned(owned) => owned.iter().any(|part| self.glue(part) != Glue::Nothing),
            Captures::Unknown => true,
        }
    }

    /// What dropping a value of `ty` runs. A type parameter's is the function its item is handed
    /// that drops one, where the item may drop its values, or its `Owning`'s drop, where the item
    /// takes it as one, and nothing otherwise.
    pub(crate) fn glue(&self, ty: &Type) -> Glue {
        if is_leaf_no_glue(ty) {
            return Glue::Nothing;
        }
        let cacheable = !ty.flags().has_type_param() && !ty.flags().has_projection();
        if cacheable && let Some(&cached) = self.glue_cache.borrow().concrete.get(ty) {
            return cached;
        }
        let glue = self.glue_within(ty, &mut FxHashSet::default());
        if cacheable {
            self.glue_cache
                .borrow_mut()
                .concrete
                .insert(ty.clone(), glue);
        }
        glue
    }

    fn glue_within(&self, ty: &Type, visiting: &mut FxHashSet<Type>) -> Glue {
        if is_leaf_no_glue(ty) {
            return Glue::Nothing;
        }
        if visiting.is_empty()
            && !ty.flags().has_type_param()
            && !ty.flags().has_projection()
            && let Some(&cached) = self.glue_cache.borrow().concrete.get(ty)
        {
            return cached;
        }
        if !visiting.insert(ty.clone()) {
            return Glue::Nothing;
        }
        let glue = match ty {
            Type::Adt(symbol, arguments, constants) => match self.context.index.adt(*symbol) {
                Some(adt) => self.adt_glue(adt, (arguments, constants), visiting),
                None => {
                    self.error_unplaced(
                        "rydshift: drop analysis reached an ADT absent from the crate index",
                    );
                    Glue::Nothing
                }
            },
            Type::Tuple(fields) => self.parts_glue(fields, visiting),
            Type::Array { element, .. } => self.glue_within(element, visiting),
            Type::Std(std_type, arguments) => self.std_glue(*std_type, arguments, visiting),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Slice(_) => Glue::Nothing,
            // What conforms for a value names an argument of a structure of the platform's, which
            // holds none of Rust's.
            Type::Projection {
                associated: AssociatedTypeId::Std(StdAssociatedType::Content),
                ..
            } => Glue::Nothing,
            // What a bound by the standard library gives is dropped by the function generic code
            // is handed for it, or by the witness of the bound.
            Type::Projection {
                trait_ref,
                associated: AssociatedTypeId::Std(associated),
            } => {
                if self.projected_drop_glue(ty).is_some() {
                    Glue::Runs
                } else if let Some(known) = self.known_projection(ty) {
                    self.glue_within(&known, visiting)
                } else if self.erased_item_bound(trait_ref, *associated).is_some()
                    || self.declared_bound(trait_ref, *associated).is_some()
                    || self.witness_drops(trait_ref, *associated)
                {
                    Glue::Runs
                } else {
                    self.error_at(
                        self.glue_at.get(),
                        "rydshift: standard projection drop analysis found neither its handed glue nor its witness glue",
                    );
                    Glue::Nothing
                }
            }
            // What a bound by a trait of the crate's gives is dropped by the glue the code is
            // handed for it, as a type holds it, or by the witness of the bound.
            Type::Projection { .. } if self.projected_drop_glue(ty).is_some() => Glue::Runs,
            Type::Projection { .. } if let Some(known) = self.known_projection(ty) => {
                self.glue_within(&known, visiting)
            }
            Type::Projection {
                trait_ref,
                associated,
            } => self.projection_glue(trait_ref, associated),
            // A `dyn Future` drops what its future holds, and a trait object of the crate's the
            // value it was made of.
            Type::TraitObject(object) => {
                if runtime_future_output(ty).is_some() || object_holds(object.trait_id) {
                    Glue::Runs
                } else {
                    Glue::Nothing
                }
            }
            // A parameter taken as the runtime's `Owning` drops what it holds itself.
            Type::Parameter(param) => {
                if self.owning_erased(param)
                    || self
                        .dropping
                        .borrow()
                        .iter()
                        .any(|(dropped, _)| dropped == param)
                {
                    Glue::Runs
                } else {
                    match self
                        .held_glues
                        .borrow()
                        .iter()
                        .find(|(dropped, _)| dropped == param)
                    {
                        Some((_, HeldGlue::Kind(_))) => Glue::Runs,
                        Some((_, HeldGlue::Unhanded)) => {
                            self.error_unplaced(
                                "rydshift: a trait default drops a parameter its protocol does not hand glue for",
                            );
                            Glue::Nothing
                        }
                        None => Glue::Nothing,
                    }
                }
            }
            // A future of what Swift awaits cancels its task; any other value of the platform's
            // is Swift's to release.
            Type::Host(host) => match host.as_ref() {
                HostType::Swift(SwiftHostType::Pending { .. }) => Glue::Runs,
                HostType::Swift(
                    SwiftHostType::Class { .. }
                    | SwiftHostType::Existential { .. }
                    | SwiftHostType::Structure { .. }
                    | SwiftHostType::Error
                    | SwiftHostType::Platform
                    | SwiftHostType::MainThread
                    | SwiftHostType::Available(_)
                    | SwiftHostType::Opaque { .. },
                )
                | HostType::Web(_) => Glue::Nothing,
            },
            // A closure that owns a value with glue, and a `dyn Fn…`, is the runtime's `Owning`,
            // which drops what it owns.
            Type::Function { captures, .. } => match captures {
                Captures::None | Captures::Pointer => Glue::Nothing,
                Captures::Owned(owned) => self.parts_glue(owned, visiting),
                Captures::Unknown => Glue::Runs,
            },
        };
        visiting.remove(ty);
        glue
    }

    /// What dropping each of `parts` runs.
    fn parts_glue(&self, parts: &[Type], visiting: &mut FxHashSet<Type>) -> Glue {
        for part in parts {
            if self.glue_within(part, visiting) == Glue::Runs {
                return Glue::Runs;
            }
        }
        Glue::Nothing
    }

    /// The glue of what a pointer owns of `parts`: each of them, but each element of a slice,
    /// which the pointer owns as a whole.
    fn owned_glue(&self, parts: &[Type], visiting: &mut FxHashSet<Type>) -> Glue {
        for part in parts {
            let owned = if let Type::Slice(element) = part {
                element
            } else {
                part
            };
            if self.glue_within(owned, visiting) == Glue::Runs {
                return Glue::Runs;
            }
        }
        Glue::Nothing
    }

    /// Whether a value of `ty` has glue to run, reporting at `span` glue that is not generated.
    pub(crate) fn has_glue(&self, ty: &Type, span: SpanId) -> Option<bool> {
        let outer = self.glue_at.replace(Some(span));
        let glue = self.glue(ty);
        self.glue_at.set(outer);
        Some(glue == Glue::Runs)
    }

    /// What drops `value`, of `ty`: nothing where it has no glue.
    pub(crate) fn drop_value(
        &self,
        ty: &Type,
        value: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        if !self.has_glue(ty, span)? {
            return Some(Vec::new());
        }
        Some(match ty {
            Type::Adt(symbol, arguments, const_arguments) => {
                self.adt_drop_call(ty, *symbol, arguments, const_arguments, value, span)?
            }
            Type::Tuple(fields) => {
                let single = fields.len() == 1;
                let mut drops = Vec::new();
                for (index, field) in fields.iter().enumerate() {
                    let part = if single {
                        value.clone().member("_0")
                    } else {
                        value.clone().member(&index.to_string())
                    };
                    drops.push(self.drop_value(field, part, span)?);
                }
                drop_each(drops)
            }
            Type::Array { element, .. } => self.drop_all(element, value, span)?,
            Type::Std(std_type, arguments) => {
                self.std_drop(ty, *std_type, arguments, value, span)?
            }
            // A parameter taken as the runtime's `Owning` drops what it holds.
            Type::Parameter(param) if self.owning_erased(param) => vec![Statement::Expression(
                value.member("drop").call(Vec::new()).tried(),
            )],
            // A value of a type parameter is dropped by the glue type the item or witness is
            // handed.
            Type::Parameter(param) => {
                let glue = self
                    .held_glues
                    .borrow()
                    .iter()
                    .find(|(dropped, _)| dropped == param)
                    .and_then(|(_, glue)| glue.callee());
                if let Some(callee) = glue {
                    return Some(vec![Statement::Expression(
                        callee.call(vec![value]).tried(),
                    )]);
                }
                let dropping = self.dropping.borrow();
                if !dropping.iter().any(|(dropped, _)| dropped == param) {
                    self.error(
                        span,
                        "rydshift: the drop of a type parameter with no glue that drops one",
                    );
                    return None;
                }
                vec![Statement::Expression(
                    Expression::TypeName(drop_glue_parameter(param))
                        .member("drop")
                        .call(vec![value])
                        .tried(),
                )]
            }
            // A future of what Swift awaits cancels its task, and a `dyn Future` drops its future.
            Type::Host(_) | Type::TraitObject(_) if runtime_future_output(ty).is_some() => {
                vec![Statement::Expression(
                    value.member("drop").call(Vec::new()).tried(),
                )]
            }
            Type::Function { .. } => vec![Statement::Expression(
                value.member("drop").call(Vec::new()).tried(),
            )],
            // A trait object of the crate's runs the glue it was made with.
            Type::TraitObject(object) if object_holds(object.trait_id) => {
                vec![Statement::Expression(
                    value.member("drop").call(Vec::new()).tried(),
                )]
            }
            Type::Projection {
                trait_ref,
                associated: id @ AssociatedTypeId::Std(associated),
            } => {
                if let Some(glue) = self.projected_drop_glue(ty) {
                    vec![Statement::Expression(
                        Expression::TypeName(glue)
                            .member("drop")
                            .call(vec![value])
                            .tried(),
                    )]
                } else if let Some(known) = self.known_projection(ty) {
                    self.drop_value(&known, value, span)?
                } else if let Some(glue) =
                    match self.erased_item_glue(trait_ref, *associated, span)? {
                        Some(glue) => Some(glue),
                        None => self.declared_bound_glue(trait_ref, *associated, span)?,
                    }
                {
                    vec![Statement::Expression(
                        Expression::TypeName(glue)
                            .member("drop")
                            .call(vec![value])
                            .tried(),
                    )]
                } else if self.witness_drops(trait_ref, *associated) {
                    self.projection_drop(trait_ref, id, value, span)?
                } else {
                    self.error(
                        span,
                        "rydshift: the drop of what a bound gives with no glue that drops it",
                    );
                    return None;
                }
            }
            Type::Projection { .. } if let Some(glue) = self.projected_drop_glue(ty) => {
                vec![Statement::Expression(
                    Expression::TypeName(glue)
                        .member("drop")
                        .call(vec![value])
                        .tried(),
                )]
            }
            Type::Projection { .. } if let Some(known) = self.known_projection(ty) => {
                self.drop_value(&known, value, span)?
            }
            Type::Projection {
                trait_ref,
                associated,
            } => self.projection_drop(trait_ref, associated, value, span)?,
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Slice(_)
            | Type::TraitObject(_)
            | Type::Host(_) => return self.no_glue(span),
        })
    }

    /// `iterator`, of items of `item`, as one that drops those the standard library drops,
    /// where they have a destructor.
    pub(crate) fn items_dropped(
        &self,
        iterator: Expression,
        item: &Type,
        span: SpanId,
    ) -> Option<Expression> {
        if !self.has_glue(item, span)? {
            return Some(iterator);
        }
        Some(
            iterator
                .member("dropping")
                .call(vec![self.dropping_closure(item, span)?]),
        )
    }

    /// A closure that drops the value of `ty` it is handed.
    pub(crate) fn dropping_closure(&self, ty: &Type, span: SpanId) -> Option<Expression> {
        Some(Expression::Closure {
            params: vec![("dropped".to_owned(), self.swift_type(ty, Some(span))?)],
            throws: Some(panics()),
            output: SwiftType::unit(),
            body: self.drop_value(ty, Expression::name("dropped"), span)?,
        })
    }

    /// The drop of a value whose type `has_glue` said has none.
    pub(super) fn no_glue(&self, span: SpanId) -> Option<Vec<Statement>> {
        self.error(span, "rydshift: drop glue of a type it has no glue for");
        None
    }

    /// Drops each element of the array `values`, in order.
    pub(super) fn drop_all(
        &self,
        element: &Type,
        values: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let ty = self.swift_type(element, Some(span))?;
        let glue = self.drop_value(element, Expression::name("element"), span)?;
        Some(vec![Statement::Expression(
            Runtime::Panics
                .value()
                .member("dropAll")
                .call(vec![
                    values,
                    Expression::Closure {
                        params: vec![("element".to_owned(), ty)],
                        throws: Some(panics()),
                        output: SwiftType::unit(),
                        body: glue,
                    },
                ])
                .tried(),
        )])
    }
}

/// Whether a trait object of `trait_id` drops the value it was made of: one of the crate's, or the
/// runtime's of a standard trait, but a closure's, whose drop is its own (`body/closures.rs`).
fn object_holds(trait_id: TraitId) -> bool {
    !callable(trait_id)
}
