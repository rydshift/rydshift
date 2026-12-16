//! What of a function's signature crosses by an adapter, and how each value is held.

use rustc_abi::ExternAbi;
use rustc_attr_ir::LangItem;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt};
use rustc_span::{Symbol, sym};
use rydshift_ir::std_item::{StdTrait, StdType};

use super::super::super::std_type_of;
use crate::resolve::Resolver;
use crate::resolve::paths::in_standard_library;
use crate::resolve::selection::std_trait_def;

/// Which side makes a value of another's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Way {
    /// The program gives it to the island.
    Taken,
    /// The island gives it to the program.
    Given,
}

/// What holds a trait object.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Holder {
    Shared,
    Mutable,
    Boxed,
}

/// What holds a future.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum FutureHolder {
    /// It is held as itself: a parameter's type, or an `impl Trait` given back.
    Value,
    Boxed,
    /// A box of it, pinned.
    Pinned,
}

/// What holds other values, each of which crosses on its own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Container {
    Option,
    Result,
    ControlFlow,
    Tuple,
    Boxed,
    Vector,
    Array,
    /// A struct or an enum of a crate's own, whose fields cross as a tuple of them: an enum's as
    /// a `Result` of its first variant's or of the rest.
    Record(DefId),
}

/// How a value crosses.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Form<'tcx> {
    /// As any island function takes or gives it.
    Same,
    /// `object`, a trait object, by an island value or a host proxy.
    Object {
        holder: Holder,
        object: Ty<'tcx>,
    },
    /// `future`, a trait object, a parameter's type or an `impl Trait`, the same way.
    Future {
        holder: FutureHolder,
        future: Ty<'tcx>,
    },
    /// A trait object in an allocation both sides share, an `Rc`'s or an `Arc`'s, or a weak
    /// reference to one, which crosses as itself (`objects.rs`).
    SharedObject(Ty<'tcx>),
    /// An `impl Trait` given back that is no future.
    Opaque(Ty<'tcx>),
    /// A function pointer.
    Pointer(Ty<'tcx>),
    Each(Container, Vec<Ty<'tcx>>),
}

/// The trait `Future`.
pub(super) fn future_trait(tcx: TyCtxt<'_>) -> Option<rustc_hir::def_id::DefId> {
    tcx.lang_items().get(LangItem::Future)
}

/// Whether `object`, a trait object, is one of the error trait, which crosses as any error does.
fn is_error(tcx: TyCtxt<'_>, object: Ty<'_>) -> bool {
    matches!(object.kind(), ty::Dynamic(predicates, _)
        if predicates.principal_def_id().is_some()
            && predicates.principal_def_id() == std_trait_def(tcx, StdTrait::Error))
}

/// Whether `object` is a trait object the other side can hold an object of its own as: one of a
/// trait, and not of the one that says what type a value is.
fn is_object(tcx: TyCtxt<'_>, object: Ty<'_>) -> bool {
    matches!(object.kind(), ty::Dynamic(predicates, _)
    if predicates.principal_def_id().is_some_and(|principal| {
        !tcx.is_diagnostic_item(Symbol::intern("Any"), principal)
    }))
}

/// Whether `object` is a trait object of `Future`.
fn is_future_object(tcx: TyCtxt<'_>, object: Ty<'_>) -> bool {
    matches!(object.kind(), ty::Dynamic(predicates, _)
        if predicates.principal_def_id().is_some()
            && predicates.principal_def_id() == future_trait(tcx))
}

/// Whether `ty` names a type only an adapter carries across, which no other value holding it
/// does, itself or in a field of a record of a crate's own.
fn holds_adapted<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> bool {
    holds_adapted_within(tcx, ty, &mut Vec::new())
}

fn holds_adapted_within<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, seen: &mut Vec<DefId>) -> bool {
    ty.walk()
        .filter_map(|part| part.as_type())
        .any(|part| match part.kind() {
            ty::Dynamic(..) => !is_error(tcx, part),
            ty::FnPtr(..) => true,
            ty::Alias(_, alias) => matches!(alias.kind, ty::AliasTyKind::Opaque { .. }),
            ty::Adt(adt, _) if !seen.contains(&adt.did()) => {
                seen.push(adt.did());
                record_fields(tcx, part).is_some_and(|variants| {
                    variants
                        .into_iter()
                        .flatten()
                        .any(|field| holds_adapted_within(tcx, field, seen))
                })
            }
            _ => false,
        })
}

/// The types of the fields of each variant of `ty`, where it is a struct or an enum of a crate
/// other than the standard library's.
pub(super) fn record_fields<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Vec<Vec<Ty<'tcx>>>> {
    let ty::Adt(adt, arguments) = ty.kind() else {
        return None;
    };
    if adt.is_union() || in_standard_library(tcx, adt.did().krate) {
        return None;
    }
    Some(
        adt.variants()
            .iter()
            .map(|variant| {
                variant
                    .fields
                    .iter()
                    .map(|field| field.ty(tcx, arguments).skip_normalization())
                    .collect()
            })
            .collect(),
    )
}

/// What the bounds of `ty`, a type parameter of `def` or an `impl Trait`, say it is: a future and
/// no more than what may move to another thread.
fn is_only_future<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    clauses: impl IntoIterator<Item = ty::Clause<'tcx>>,
) -> Option<bool> {
    let mut future = false;
    let mut other = false;
    for clause in clauses {
        let Some(predicate) = clause.as_trait_clause() else {
            continue;
        };
        if predicate.self_ty().skip_binder() != ty {
            continue;
        }
        let bound = predicate.def_id();
        if Some(bound) == future_trait(tcx) {
            future = true;
        } else if !tcx.trait_is_auto(bound)
            && ![LangItem::Sized, LangItem::MetaSized, LangItem::PointeeSized]
                .into_iter()
                .any(|item| tcx.is_lang_item(bound, item))
        {
            other = true;
        }
    }
    future.then_some(!other)
}

/// The bounds of the `impl Trait` type `opaque`, each of the type itself.
pub(super) fn opaque_bounds<'tcx>(
    tcx: TyCtxt<'tcx>,
    opaque: Ty<'tcx>,
) -> Option<Vec<ty::Clause<'tcx>>> {
    let ty::Alias(_, alias) = opaque.kind() else {
        return None;
    };
    let ty::AliasTyKind::Opaque { def_id } = alias.kind else {
        return None;
    };
    Some(
        tcx.explicit_item_bounds(def_id)
            .iter_instantiated_copied(tcx, alias.args)
            .map(|bound| bound.skip_normalization().0)
            .collect(),
    )
}

/// Whether Rust takes `pointer`, a function pointer, for a function: it is safe, of Rust's own
/// ABI, takes as many arguments as it names, and borrows for no lifetime but its own.
fn is_function<'tcx>(tcx: TyCtxt<'tcx>, pointer: Ty<'tcx>) -> bool {
    let ty::FnPtr(..) = pointer.kind() else {
        return false;
    };
    let signature = pointer.fn_sig(tcx);
    signature.safety().is_safe()
        && signature.abi() == ExternAbi::Rust
        && !signature.c_variadic()
        && !pointer.has_free_regions()
        && !pointer.has_param()
}

/// What `ty` is a value of, crossing `way` in a signature of a function whose bounds are
/// `clauses`, or nothing where no adapter carries it across.
pub(super) fn form<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    way: Way,
    clauses: &[ty::Clause<'tcx>],
) -> Option<Form<'tcx>> {
    form_within(tcx, ty, way, clauses, &mut Vec::new())
}

/// The same, within the records `within` whose fields are crossed already: one that holds
/// itself has no conversion of a finite size.
fn form_within<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    way: Way,
    clauses: &[ty::Clause<'tcx>],
    within: &mut Vec<DefId>,
) -> Option<Form<'tcx>> {
    match ty.kind() {
        ty::Ref(_, object, mutability) if is_object(tcx, *object) && !is_error(tcx, *object) => {
            return (!is_future_object(tcx, *object)).then_some(Form::Object {
                holder: if mutability.is_mut() {
                    Holder::Mutable
                } else {
                    Holder::Shared
                },
                object: *object,
            });
        }
        ty::FnPtr(..) => return is_function(tcx, ty).then_some(Form::Pointer(ty)),
        ty::Alias(..) if way == Way::Given && opaque_bounds(tcx, ty).is_some() => {
            let bounds = opaque_bounds(tcx, ty)?;
            return match is_only_future(tcx, ty, bounds) {
                Some(true) => Some(Form::Future {
                    holder: FutureHolder::Value,
                    future: ty,
                }),
                Some(false) => None,
                None => Some(Form::Opaque(ty)),
            };
        }
        ty::Param(_) if way == Way::Taken => {
            return match is_only_future(tcx, ty, clauses.iter().copied()) {
                Some(true) => Some(Form::Future {
                    holder: FutureHolder::Value,
                    future: ty,
                }),
                Some(false) | None => Some(Form::Same),
            };
        }
        ty::Tuple(fields) if holds_adapted(tcx, ty) => {
            return each(
                tcx,
                Container::Tuple,
                fields.iter().collect(),
                way,
                clauses,
                within,
            );
        }
        ty::Array(element, length)
            if holds_adapted(tcx, ty) && length.try_to_target_usize(tcx).is_some() =>
        {
            return each(tcx, Container::Array, vec![*element], way, clauses, within);
        }
        ty::Adt(adt, arguments) if holds_adapted(tcx, ty) => {
            let first = arguments.types().next()?;
            let item = |name| tcx.is_diagnostic_item(name, adt.did());
            if adt.is_box() && is_future_object(tcx, first) {
                return Some(Form::Future {
                    holder: FutureHolder::Boxed,
                    future: first,
                });
            }
            if matches!(
                std_type_of(tcx, ty),
                Some(StdType::Rc | StdType::Weak)
            ) && is_object(tcx, first)
                && !is_error(tcx, first)
                && !is_future_object(tcx, first)
            {
                return Some(Form::SharedObject(first));
            }
            if adt.is_box() && is_object(tcx, first) {
                return (!is_error(tcx, first)).then_some(Form::Object {
                    holder: Holder::Boxed,
                    object: first,
                });
            }
            if tcx.is_lang_item(adt.did(), LangItem::Pin) {
                let boxed = match first.kind() {
                    ty::Adt(held, arguments) if held.is_box() => arguments.types().next(),
                    _ => None,
                };
                return boxed
                    .filter(|future| is_future_object(tcx, *future))
                    .map(|future| Form::Future {
                        holder: FutureHolder::Pinned,
                        future,
                    });
            }
            let container = if adt.is_box() {
                Container::Boxed
            } else if item(sym::Option) {
                Container::Option
            } else if item(sym::Result) {
                Container::Result
            } else if item(sym::ControlFlow) {
                Container::ControlFlow
            } else if item(sym::Vec) {
                Container::Vector
            } else if let Some(fields) = record_fields(tcx, ty) {
                if within.contains(&adt.did()) {
                    return None;
                }
                within.push(adt.did());
                let form = each(
                    tcx,
                    Container::Record(adt.did()),
                    fields.into_iter().flatten().collect(),
                    way,
                    clauses,
                    within,
                );
                within.pop();
                return form;
            } else {
                return None;
            };
            let parts = match container {
                Container::Result | Container::ControlFlow => arguments.types().take(2).collect(),
                Container::Option
                | Container::Tuple
                | Container::Boxed
                | Container::Vector
                | Container::Array
                | Container::Record(_) => vec![first],
            };
            return each(tcx, container, parts, way, clauses, within);
        }
        _ => {}
    }
    (!holds_adapted(tcx, ty)).then_some(Form::Same)
}

/// A container whose `parts` each cross.
fn each<'tcx>(
    tcx: TyCtxt<'tcx>,
    container: Container,
    parts: Vec<Ty<'tcx>>,
    way: Way,
    clauses: &[ty::Clause<'tcx>],
    within: &mut Vec<DefId>,
) -> Option<Form<'tcx>> {
    for part in &parts {
        form_within(tcx, *part, way, clauses, within)?;
    }
    Some(Form::Each(container, parts))
}

/// Whether `ty` holds a value of a parameter's type that is a future, as a vector of them does: the
/// island holds one as a future of another type, which is made of each value alone.
fn buries_future<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, clauses: &[ty::Clause<'tcx>]) -> bool {
    let mut parts = ty.walk();
    while let Some(part) = parts.next() {
        let Some(part) = part.as_type() else {
            continue;
        };
        match part.kind() {
            // What a future answers is no future of the parameter's.
            ty::Alias(..) => parts.skip_current_subtree(),
            ty::Param(_)
                if part != ty && is_only_future(tcx, part, clauses.iter().copied()).is_some() =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
}

/// Whether `def` crosses by an adapter: something it takes or gives does, and every other value
/// it takes or gives is one an island function may.
pub(in crate::resolve::classify) fn adapts(resolver: &Resolver<'_>, def: LocalDefId) -> bool {
    let tcx = resolver.tcx;
    // The island function an adapter calls takes what crosses by the adapter as it is.
    if super::is_half(tcx, def.to_def_id()) {
        return false;
    }
    let signature = tcx.liberate_late_bound_regions(
        def.to_def_id(),
        tcx.fn_sig(def).instantiate_identity().skip_normalization(),
    );
    if signature.c_variadic() {
        return false;
    }
    let clauses: Vec<ty::Clause<'_>> = super::super::clauses(tcx, def.to_def_id()).collect();
    let mut adapted = false;
    let values = signature
        .inputs()
        .iter()
        .map(|input| (*input, Way::Taken))
        .chain([(signature.output(), Way::Given)]);
    for (ty, way) in values {
        if buries_future(tcx, ty, &clauses) {
            return false;
        }
        match form(tcx, ty, way, &clauses) {
            Some(Form::Same) => {}
            Some(_) => adapted = true,
            None => return false,
        }
    }
    adapted
}
