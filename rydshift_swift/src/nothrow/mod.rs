//! Conservative static panic-freedom ("nothrow") inference for crate-internal Swift functions
//! under `Panics::Throw`.
//!
//! Only non-reachable, non-generic, non-tracked module or local-inherent functions whose bodies
//! and values cannot trigger any throwing Swift lowering are marked non-throwing. Because `swiftc`
//! treats `no_throw_in_try` as an error, every call site of a marked function omits `try` and no
//! marked function may ever be referenced as a function value.

mod expr;

use rustc_hash::{FxHashMap, FxHashSet};
use rydshift_ir::backend::Items;
use rydshift_ir::call::CallItem;
use rydshift_ir::decisions::Decided;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::{Code, Function, FunctionKind, Item};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::translation::Panics;
use rydshift_ir::types::Type;
use rydshift_ir::walk_ref::visit_expression;
use rydshift_ir::{Crate, CrateKind};

use crate::index::CrateIndex;

/// Computes the set of crate-internal functions that are guaranteed never to throw in Swift.
pub(crate) fn infer(
    krate: &Crate,
    index: &CrateIndex<'_>,
    decisions: &FxHashMap<SymbolId, &Decided>,
    items: &Items,
) -> FxHashSet<SymbolId> {
    if krate.program.panics != Panics::Throw {
        return FxHashSet::default();
    }
    let taken_as_value = functions_used_as_values(krate);
    let entry_symbol = match &krate.kind {
        CrateKind::Binary { entry: Some(entry) } => Some(entry.symbol),
        CrateKind::Binary { entry: None } | CrateKind::Library => None,
    };
    let mut candidates: Vec<&Function> = Vec::new();
    for module in &krate.modules {
        for item in &module.items {
            match item {
                Item::Function(function) => {
                    if is_eligible(krate, index, function, entry_symbol, &taken_as_value, items) {
                        candidates.push(function);
                    }
                }
                Item::Impl(implementation)
                    if implementation.trait_ref.is_none()
                        && implementation.generics.params.is_empty()
                        && implementation.generics.bounds.is_empty()
                        && matches!(
                            &implementation.self_ty,
                            Type::Adt(sym, args, consts)
                                if sym.krate == krate.key && args.is_empty() && consts.is_empty()
                        ) =>
                {
                    for function in &implementation.functions {
                        if is_eligible(krate, index, function, entry_symbol, &taken_as_value, items)
                        {
                            candidates.push(function);
                        }
                    }
                }
                Item::Impl(_)
                | Item::Adt(_)
                | Item::TypeAlias(_)
                | Item::Constant(_)
                | Item::Trait(_) => {}
            }
        }
    }
    if candidates.is_empty() {
        return FxHashSet::default();
    }
    let mut nothrow: FxHashSet<SymbolId> =
        candidates.iter().map(|function| function.symbol).collect();
    loop {
        let mut changed = false;
        for function in &candidates {
            if !nothrow.contains(&function.symbol) {
                continue;
            }
            let decided = decisions
                .get(&function.symbol)
                .copied()
                .unwrap_or_else(|| krate.decisions.crate_wide());
            let Code::Body { body, .. } = &function.code else {
                nothrow.remove(&function.symbol);
                changed = true;
                continue;
            };
            if !expr::expr_is_nothrow(&body.value, decided.overflow, index, &nothrow) {
                nothrow.remove(&function.symbol);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    nothrow
}

fn is_eligible(
    krate: &Crate,
    index: &CrateIndex<'_>,
    function: &Function,
    entry_symbol: Option<SymbolId>,
    taken_as_value: &FxHashSet<SymbolId>,
    items: &Items,
) -> bool {
    if function.reachable
        || function.kind != FunctionKind::Function
        || function.caller.tracks()
        || !function.generics.params.is_empty()
        || !function.generics.bounds.is_empty()
        || entry_symbol == Some(function.symbol)
        || taken_as_value.contains(&function.symbol)
        || !items.includes(function.symbol)
    {
        return false;
    }
    let Code::Body { params, body } = &function.code else {
        return false;
    };
    if !body.erased.is_empty() {
        return false;
    }
    let mut visiting = FxHashSet::default();
    if !type_has_no_drop(&function.output, krate, index, &mut visiting) {
        return false;
    }
    if !params
        .iter()
        .all(|param| type_has_no_drop(&param.ty, krate, index, &mut visiting))
    {
        return false;
    }
    body.locals
        .iter()
        .all(|local| type_has_no_drop(&local.ty, krate, index, &mut visiting))
}

/// Collects every function symbol referenced as a value (function item or pointer) anywhere in
/// `krate` so it keeps `throws(Panic)` to match Swift function pointer types.
fn functions_used_as_values(krate: &Crate) -> FxHashSet<SymbolId> {
    let mut used = FxHashSet::default();
    let mut inspect = |expr: &Expression| match &expr.kind {
        ExpressionKind::Item(symbol) => {
            used.insert(*symbol);
        }
        ExpressionKind::Function(call) => {
            if let CallItem::Function(symbol) = call.item {
                used.insert(symbol);
            }
        }
        _ => {}
    };
    for module in &krate.modules {
        for item in &module.items {
            match item {
                Item::Function(function) => {
                    if let Code::Body { body, .. } = &function.code {
                        visit_expression(&body.value, &mut inspect);
                    }
                }
                Item::Constant(constant) => visit_expression(&constant.body.value, &mut inspect),
                Item::Impl(implementation) => {
                    for function in &implementation.functions {
                        if let Code::Body { body, .. } = &function.code {
                            visit_expression(&body.value, &mut inspect);
                        }
                    }
                }
                Item::Trait(trait_item) => {
                    for method in &trait_item.methods {
                        if let Some(default) = &method.default
                            && let Code::Body { body, .. } = &default.code
                        {
                            visit_expression(&body.value, &mut inspect);
                        }
                    }
                }
                Item::Adt(_) | Item::TypeAlias(_) => {}
            }
        }
    }
    used
}

fn type_has_no_drop(
    ty: &Type,
    krate: &Crate,
    index: &CrateIndex<'_>,
    visiting: &mut FxHashSet<SymbolId>,
) -> bool {
    match ty {
        Type::Unit | Type::Never | Type::Bool | Type::Char | Type::Int(_) | Type::Float(_) => true,
        Type::Reference { pointee, .. } => type_has_no_drop(pointee, krate, index, visiting),
        Type::Tuple(parts) => parts
            .iter()
            .all(|part| type_has_no_drop(part, krate, index, visiting)),
        Type::Array { element, .. } => type_has_no_drop(element, krate, index, visiting),
        Type::Std(
            StdType::Option | StdType::Result | StdType::Range | StdType::RangeInclusive,
            args,
        ) => args
            .iter()
            .all(|arg| type_has_no_drop(arg, krate, index, visiting)),
        Type::Adt(symbol, args, consts)
            if args.is_empty() && consts.is_empty() && symbol.krate == krate.key =>
        {
            if !visiting.insert(*symbol) {
                return true;
            }
            let ok = index.adt(*symbol).is_some_and(|adt| {
                adt.destructor.is_none()
                    && adt.generics.params.is_empty()
                    && adt.fields().is_some_and(|fields| {
                        fields.variants.iter().all(|variant| {
                            variant
                                .fields
                                .iter()
                                .all(|field| type_has_no_drop(&field.ty, krate, index, visiting))
                        })
                    })
            });
            visiting.remove(symbol);
            ok
        }
        _ => false,
    }
}
