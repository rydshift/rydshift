//! Free items and the walk that resolves a module.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId, LocalModId};
use rustc_middle::ty::{Ty as RustTy, TypingEnv, Unnormalized};
use rydshift_ir::host::web::{RuntimeOperation, WebOperation};
use rydshift_ir::island::home::{Island, IslandExport, IslandParam, Reached};
use rydshift_ir::island::select::Through;
use rydshift_ir::item::{
    CallerKind, Code, Constant, ConstantKind, ConstantRead, Function, FunctionKind, Item,
    ThreadLocalInit, TypeAlias,
};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::Resolver;
use super::body::BodyResolver;
use super::calls::instances::instances;
use super::calls::proxied::proxied;
use super::host::{AppleItem, HostItem, WebItem};
use super::thread_local::ThreadLocalPart;
use adts::resolve_adt;
use declarations::{declare_impl_symbol, declare_opaque_return_symbol, declare_symbol};
pub(in crate::resolve) use traits::generic_over_values;
use traits::{resolve_impl, resolve_trait};

/// The items of `module`. What a `thread_local!` writes in the body of its key is the key's,
/// and none of it is an item of the IR.
pub(super) fn free_items(resolver: &Resolver<'_>, module: LocalDefId) -> Vec<LocalDefId> {
    resolver
        .tcx
        .hir_module_items(LocalModId::new_unchecked(module))
        .free_items()
        .map(|item| item.owner_id.def_id)
        .filter(|item| {
            !matches!(
                resolver.thread_local_part(*item),
                Some(ThreadLocalPart::Initializer | ThreadLocalPart::Expansion)
            )
        })
        .collect()
}

pub fn declare_items(resolver: &Resolver<'_>, module: LocalDefId) {
    let tcx = resolver.tcx;
    let Some(module_id) = resolver.module_of(module) else {
        return;
    };
    let mut impls = 0_usize;
    for def_id in free_items(resolver, module) {
        match tcx.def_kind(def_id) {
            DefKind::Fn
            | DefKind::Struct
            | DefKind::Enum
            | DefKind::Union
            | DefKind::Trait
            | DefKind::TyAlias
            | DefKind::Const
            | DefKind::Static { .. } => {
                // The platform's types are its own, and no item of the crate.
                if resolver.is_host_type(def_id.to_def_id()) {
                    continue;
                }
                declare_symbol(resolver, module_id, def_id);
                if tcx.def_kind(def_id) == DefKind::Trait {
                    for associated in tcx.associated_item_def_ids(def_id) {
                        let Some(local) = associated.as_local() else {
                            continue;
                        };
                        if tcx.associated_item(*associated).is_impl_trait_in_trait() {
                            declare_opaque_return_symbol(resolver, module_id, local);
                        } else {
                            declare_symbol(resolver, module_id, local);
                        }
                    }
                }
            }
            DefKind::Impl { .. } => {
                declare_impl_symbol(resolver, module_id, def_id, impls);
                impls = impls.saturating_add(1);
                for associated in tcx.associated_item_def_ids(def_id) {
                    let Some(local) = associated.as_local() else {
                        continue;
                    };
                    if tcx.associated_item(*associated).is_impl_trait_in_trait() {
                        declare_opaque_return_symbol(resolver, module_id, local);
                    } else if matches!(
                        tcx.def_kind(*associated),
                        DefKind::AssocFn | DefKind::AssocConst | DefKind::AssocTy
                    ) {
                        declare_symbol(resolver, module_id, local);
                    }
                }
            }
            // Classification says what each of these needs; none is an item of the IR.
            DefKind::ForeignMod | DefKind::ForeignTy | DefKind::GlobalAsm => {
                continue;
            }
            // A trait alias is expanded wherever it is named, and is nothing of its own.
            DefKind::Use
            | DefKind::ExternCrate
            | DefKind::Mod
            | DefKind::Macro(_)
            | DefKind::TraitAlias => continue,
            other => {
                // `hir_module_items().free_items()` yields item owners, never associated items,
                // body owners, parameters, fields, variants, constructors or opaque children.
                resolver.error(
                    tcx.def_span(def_id),
                    format!(
                        "rydshift: {} {} is not supported",
                        tcx.def_kind_descr_article(other, def_id.to_def_id()),
                        tcx.def_kind_descr(other, def_id.to_def_id())
                    ),
                );
                continue;
            }
        }
    }
}

pub fn resolve_items(resolver: &Resolver<'_>, module: LocalDefId) -> Vec<Item> {
    let mut items = Vec::new();
    for def_id in free_items(resolver, module) {
        let _owner = resolver.enter(def_id.to_def_id());
        let resolved = items.len();
        match resolver.tcx.def_kind(def_id) {
            DefKind::Fn => items.extend(resolve_function(resolver, def_id).map(Item::Function)),
            DefKind::Struct | DefKind::Enum | DefKind::Union
                if !resolver.is_host_type(def_id.to_def_id()) =>
            {
                items.extend(resolve_adt(resolver, def_id).map(Item::Adt));
                items.extend(
                    resolver
                        .constructor_functions(def_id.to_def_id())
                        .into_iter()
                        .map(Item::Function),
                );
            }
            DefKind::TyAlias => {
                items.extend(resolve_type_alias(resolver, def_id).map(Item::TypeAlias));
            }
            DefKind::Const if resolver.tcx.generics_of(def_id).count() != 0 => {
                items.extend(resolve_generic_constant(resolver, def_id).map(Item::Function));
            }
            DefKind::Const | DefKind::Static { .. } => {
                items.extend(
                    resolve_constant(resolver, def_id)
                        .map(|constant| Item::Constant(Box::new(constant))),
                );
            }
            DefKind::Trait => items.extend(resolve_trait(resolver, def_id).map(Item::Trait)),
            DefKind::Impl { .. } => items.extend(resolve_impl(resolver, def_id).map(Item::Impl)),
            _ => {}
        }
        for item in items.iter_mut().skip(resolved) {
            resolver.hold(item);
        }
    }
    items
}

/// The alias `def_id`, unless it is set aside: rustc expands an alias wherever it is named, so
/// nothing translated names one, and one of a type only the island has is no item of the IR.
fn resolve_type_alias(resolver: &Resolver<'_>, def_id: LocalDefId) -> Option<TypeAlias> {
    let tcx = resolver.tcx;
    if resolver.is_set_aside(def_id.to_def_id()) {
        return None;
    }
    Some(TypeAlias {
        symbol: resolver.symbol_of(def_id.to_def_id())?,
        generics: resolver.generics(def_id.to_def_id()),
        ty: resolver.resolve_type(
            tcx.type_of(def_id)
                .instantiate_identity()
                .skip_normalization(),
            tcx.def_span(def_id),
        ),
        reachable: tcx.effective_visibilities(()).is_reachable(def_id),
    })
}

fn resolve_constant(resolver: &Resolver<'_>, def_id: LocalDefId) -> Option<Constant> {
    let tcx = resolver.tcx;
    if resolver.is_set_aside(def_id.to_def_id()) {
        return None;
    }
    // The key of a `thread_local!` is valued by its initializer, which each thread runs.
    let thread_local = match resolver.thread_local_part(def_id) {
        Some(ThreadLocalPart::Key { initializer }) => Some(initializer),
        Some(ThreadLocalPart::Initializer | ThreadLocalPart::Expansion) | None => None,
    };
    let valued_by = thread_local.unwrap_or(def_id);
    let (thir, root) = tcx.thir_body(valued_by).ok()?;
    let thir = thir.borrow();
    let _owner = resolver.enter(valued_by.to_def_id());
    let mut body = BodyResolver::new(resolver, &thir, valued_by.to_def_id());
    let value = match resolver.evaluated_value(def_id) {
        Some(value) => value,
        None => body.expr(root),
    };
    let body = body.finish(&[], value);
    let rust_ty = tcx
        .type_of(def_id)
        .instantiate_identity()
        .skip_normalization();
    let ty = resolver.resolve_type(rust_ty, tcx.def_span(def_id));
    let kind = match tcx.def_kind(def_id) {
        DefKind::Const if let Some(initializer) = thread_local => {
            // A `const { .. }` initializer is the expansion's constant; any other its function.
            ConstantKind::ThreadLocal(match tcx.def_kind(initializer) {
                DefKind::Const => ThreadLocalInit::Const,
                _ => ThreadLocalInit::Lazy,
            })
        }
        DefKind::Const | DefKind::AssocConst => {
            ConstantKind::Const(constant_read(resolver, rust_ty, &ty))
        }
        DefKind::Static { mutability, .. } => {
            let typing_env = TypingEnv::post_analysis(tcx, def_id.to_def_id());
            let Ok(layout) = tcx.layout_of(typing_env.as_query_input(rust_ty)) else {
                resolver.error(
                    tcx.def_span(def_id),
                    "rydshift: a static rustc lays out in no size",
                );
                return None;
            };
            ConstantKind::Static {
                mutable: mutability.is_mut(),
                size: layout.size.bytes(),
            }
        }
        _ => return None,
    };
    Some(Constant {
        symbol: resolver.symbol_of(def_id.to_def_id())?,
        ty,
        body,
        kind,
        reachable: tcx.effective_visibilities(()).is_reachable(def_id),
    })
}

/// A generic constant, as the function of its generics that gives its value.
fn resolve_generic_constant(resolver: &Resolver<'_>, def_id: LocalDefId) -> Option<Function> {
    let tcx = resolver.tcx;
    if resolver.is_set_aside(def_id.to_def_id()) {
        return None;
    }
    let symbol = resolver.symbol_of(def_id.to_def_id())?;
    let (thir, root) = tcx.thir_body(def_id).ok()?;
    let thir = thir.borrow();
    let output = resolver.resolve_type(
        tcx.type_of(def_id)
            .instantiate_identity()
            .skip_normalization(),
        tcx.def_span(def_id),
    );
    let mut body = BodyResolver::new(resolver, &thir, def_id.to_def_id());
    let value = body.expr(root);
    let body = Box::new(body.finish(&[], value));
    Some(Function {
        symbol,
        kind: FunctionKind::Constant,
        caller: CallerKind::Own,
        requirement: None,
        lending: Vec::new(),
        generics: resolver.generics(def_id.to_def_id()),
        output,
        code: Code::Body {
            params: Vec::new(),
            body,
        },
        reachable: tcx.effective_visibilities(()).is_reachable(def_id),
        declared: None,
    })
}

pub(super) fn constant_read<'tcx>(
    resolver: &Resolver<'tcx>,
    rust_ty: RustTy<'tcx>,
    ty: &Type,
) -> ConstantRead {
    use rydshift_ir::std_item::StdType;
    use rydshift_ir::types::Type;

    let copy = resolver
        .tcx
        .type_is_copy_modulo_regions(resolver.typing_env(), rust_ty);
    if copy
        && (matches!(
            ty.peel_references(),
            Type::Tuple(fields) if !fields.is_empty()
        ) || matches!(
            ty.peel_references(),
            Type::Array { .. } | Type::Adt(..) | Type::Std(StdType::Result, _)
        ))
    {
        ConstantRead::Copied
    } else if copy
        || matches!(
            ty.peel_references(),
            Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::Function { .. }
                | Type::Std(StdType::String | StdType::LocalKey, _)
        )
    {
        ConstantRead::Shared
    } else {
        ConstantRead::Fresh
    }
}

fn resolve_function(resolver: &Resolver<'_>, def_id: LocalDefId) -> Option<Function> {
    let tcx = resolver.tcx;
    let caller = resolver.caller_kind(def_id.to_def_id());
    let requirement = resolver.impl_requirement(def_id.to_def_id());
    let lending = resolver.lending(def_id.to_def_id());
    if let Some(export) = resolver.island(def_id.to_def_id()) {
        // Its body is rustc's to compile. What the IR keeps is what crosses to reach it.
        let _owner = resolver.enter(def_id.to_def_id());
        resolver.gather_island_proofs(def_id.to_def_id());
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let span = tcx.def_span(def_id);
        let names = match &export.through {
            Through::Whole { entry, .. } => entry.params.clone(),
            Through::Instances(instances) => match instances.first() {
                Some(instance) => instance.entry.params.clone(),
                None => (0..signature.inputs().len())
                    .map(|index| format!("argument{index}"))
                    .collect(),
            },
        };
        let params = names
            .into_iter()
            .zip(signature.inputs())
            .map(|(name, input)| IslandParam {
                name,
                ty: resolver.resolve_type(*input, span),
            })
            .collect();
        let reached = match &export.through {
            Through::Whole { entry, forwarded } => match proxied(resolver, def_id, forwarded) {
                Some((body, proxied)) => Reached::Proxies {
                    export: IslandExport {
                        name: entry.name.clone(),
                        convention: entry.convention,
                        order: entry.order.clone(),
                        goes_home: entry.goes_home.clone(),
                        lent_text: entry.lent_text,
                        lent_values: entry.lent_values,
                        lent_layouts: entry.lent_layouts.clone(),
                    },
                    body,
                    proxied,
                },
                None => Reached::Whole(IslandExport {
                    name: entry.name.clone(),
                    convention: entry.convention,
                    order: entry.order.clone(),
                    goes_home: entry.goes_home.clone(),
                    lent_text: entry.lent_text,
                    lent_values: entry.lent_values,
                    lent_layouts: entry.lent_layouts.clone(),
                }),
            },
            Through::Instances(exported) => {
                Reached::Instances(Box::new(instances(resolver, def_id, exported)?))
            }
        };
        return Some(Function {
            symbol: resolver.symbol_of(def_id.to_def_id())?,
            kind: FunctionKind::Function,
            caller,
            requirement,
            lending,
            generics: resolver.generics(def_id.to_def_id()),
            output: resolver.resolve_type(signature.output(), span),
            code: Code::Island(Island { params, reached }),
            reachable: tcx.effective_visibilities(()).is_reachable(def_id),
            declared: resolver.declared_by_trait(def_id.to_def_id()),
        });
    }
    // A binding whose attribute was reported as meaning nothing has nothing to resolve, and
    // one that spawns a worker is only a call, which names the worker's function.
    if resolver.is_set_aside(def_id.to_def_id())
        || matches!(
            resolver.host_item(def_id.to_def_id()),
            Some(HostItem::Rejected)
        )
        || matches!(
            resolver.host_item(def_id.to_def_id()),
            Some(HostItem::Web(WebItem::Binding(binding)))
                if matches!(binding.operation, WebOperation::Runtime(RuntimeOperation::SpawnWorker))
        )
    {
        return None;
    }
    let _owner = resolver.enter(def_id.to_def_id());
    let symbol = resolver.symbol_of(def_id.to_def_id())?;
    let (thir, root) = tcx.thir_body(def_id).ok()?;
    let thir = thir.borrow();
    let signature = tcx.instantiate_bound_regions_with_erased(
        tcx.fn_sig(def_id)
            .instantiate_identity()
            .skip_normalization(),
    );
    let output_ty = tcx
        .try_normalize_erasing_regions(
            TypingEnv::post_analysis(tcx, def_id),
            Unnormalized::new_wip(signature.output()),
        )
        .unwrap_or_else(|_| signature.output());
    let output = resolver.resolve_type(output_ty, tcx.def_span(def_id));
    let mut body = BodyResolver::new(resolver, &thir, def_id.to_def_id());
    let mut params = body.params(false);
    // The body a macro writes of a function that crosses by an adapter is the island's: the
    // program calls what the adapter writes beside it, with the parameters as they are handed.
    let runtime = resolver.runtime_of(def_id);
    if runtime.is_some() {
        for param in &mut params {
            param.pattern = None;
        }
    }
    // A host binding's body is the operation on the platform, over its parameters.
    let value = match (runtime, resolver.host_item(def_id.to_def_id())) {
        (Some(runtime), _) => body.runtime_body(def_id.to_def_id(), runtime, &params)?,
        (None, Some(HostItem::Web(WebItem::Binding(binding)))) => {
            body.host_body(def_id.to_def_id(), binding, &params)
        }
        (None, Some(HostItem::Apple(AppleItem::Binding(binding)))) => {
            body.apple_body(def_id.to_def_id(), binding, &params)
        }
        (None, Some(HostItem::Apple(AppleItem::Adapting(adapting)))) => {
            body.adapting_body(def_id.to_def_id(), adapting, &params)
        }
        (None, _) => body.expr(root),
    };
    let body = Box::new(body.finish(&params, value));
    Some(Function {
        symbol,
        kind: FunctionKind::Function,
        caller,
        requirement,
        lending,
        generics: resolver.generics(def_id.to_def_id()),
        output,
        code: Code::Body { params, body },
        reachable: tcx.effective_visibilities(()).is_reachable(def_id),
        declared: resolver.declared_by_trait(def_id.to_def_id()),
    })
}

pub(in crate::resolve) fn associated_type_id(
    resolver: &Resolver<'_>,
    def_id: DefId,
) -> Option<AssociatedTypeId> {
    if resolver.is_user(def_id) {
        return resolver.symbol_of(def_id).map(AssociatedTypeId::User);
    }
    let item_name = resolver.tcx.item_name(def_id);
    let name = item_name.as_str();
    let Some(associated) = StdAssociatedType::parse(name) else {
        resolver.error(
            resolver.tcx.def_span(def_id),
            format!("rydshift: associated type `{name}` is not supported"),
        );
        return None;
    };
    Some(AssociatedTypeId::Std(associated))
}

mod adts;
mod declarations;
mod traits;
