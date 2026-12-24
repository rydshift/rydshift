//! Whether another crate's code turns a pointer into an address: what can relate where the pieces
//! it is lent lie, as `nom::Offset` subtracts two pieces' pointers. Read of the MIR of each
//! function it reaches at the types it is called at, as their THIR is their crates'.

use rustc_data_structures::fx::FxHashSet;
use rustc_hir::def_id::DefId;
use rustc_middle::mir::{BinOp, Body, CastKind, Rvalue, StatementKind, TerminatorKind};
use rustc_middle::ty::{
    EarlyBinder, GenericArgs, GenericArgsRef, Instance, InstanceKind, Ty, TyCtxt, TyKind, TypingEnv,
};

use crate::resolve::Resolver;
use crate::resolve::paths::std_key;

/// How many functions one call reaches before its code is taken to read an address.
const FUNCTIONS_READ: usize = 4096;

/// The standard library's functions, by the last part of their paths in `core::ptr`, that give a
/// pointer's address or relate two.
const ADDRESS_FUNCTIONS: [&str; 8] = [
    "addr",
    "expose_provenance",
    "offset_from",
    "offset_from_unsigned",
    "byte_offset_from",
    "byte_offset_from_unsigned",
    "eq",
    "addr_eq",
];

impl<'tcx> Resolver<'tcx> {
    /// Whether `function` of another crate, called at `arguments`, turns a pointer into an
    /// address, as `reads_addresses` finds, once for each.
    pub(super) fn reads_addresses(
        &self,
        typing_env: TypingEnv<'tcx>,
        function: DefId,
        arguments: GenericArgsRef<'tcx>,
    ) -> bool {
        let key = (function, self.tcx.erase_and_anonymize_regions(arguments));
        if let Some(known) = self.address_readers.borrow().get(&key) {
            return *known;
        }
        let found = reads_addresses(self.tcx, typing_env, key);
        self.address_readers.borrow_mut().insert(key, found);
        found
    }
}

/// Whether `function` of another crate, called at `arguments`, or anything it calls outside the
/// standard library, turns a pointer into an address. A call no body is known for, as one through
/// a trait object, is taken to.
fn reads_addresses<'tcx>(
    tcx: TyCtxt<'tcx>,
    typing_env: TypingEnv<'tcx>,
    (function, arguments): (DefId, GenericArgsRef<'tcx>),
) -> bool {
    let Some(first) = resolved(tcx, typing_env, function, arguments) else {
        return true;
    };
    let mut seen: FxHashSet<Instance<'tcx>> = FxHashSet::default();
    let mut pending = vec![first];
    while let Some(within) = pending.pop() {
        if !seen.insert(within) {
            continue;
        }
        if seen.len() > FUNCTIONS_READ {
            return true;
        }
        let InstanceKind::Item(item) = within.def else {
            continue;
        };
        if !tcx.is_mir_available(item) {
            continue;
        }
        let body = tcx.instance_mir(within.def);
        if makes_addresses(body, tcx) {
            return true;
        }
        for called in callees(body, tcx) {
            let Ok(called) = within.try_instantiate_mir_and_normalize_erasing_regions(
                tcx,
                TypingEnv::fully_monomorphized(),
                EarlyBinder::bind(tcx, called),
            ) else {
                return true;
            };
            let TyKind::FnDef(callee, callee_arguments) = called.kind() else {
                // A call of a function pointer runs code no body here says.
                return true;
            };
            if standard(tcx, *callee) {
                if gives_address(tcx, *callee) {
                    return true;
                }
                // It calls the closures and the impls it is handed through its bounds.
                for method in bound_methods(tcx, *callee, callee_arguments.skip_binder()) {
                    match method.def {
                        InstanceKind::Item(item) if !standard(tcx, item) => pending.push(method),
                        InstanceKind::Virtual(..) => return true,
                        InstanceKind::Item(_)
                        | InstanceKind::Shim(_)
                        | InstanceKind::Intrinsic(_)
                        | InstanceKind::LlvmIntrinsic(_) => {}
                    }
                }
                continue;
            }
            let Some(next) = resolved(
                tcx,
                TypingEnv::fully_monomorphized(),
                *callee,
                callee_arguments.skip_binder(),
            ) else {
                return true;
            };
            match next.def {
                InstanceKind::Item(_) => pending.push(next),
                // A shim's code is the compiler's, and turns no pointer into an address.
                InstanceKind::Shim(_)
                | InstanceKind::Intrinsic(_)
                | InstanceKind::LlvmIntrinsic(_) => {}
                InstanceKind::Virtual(..) => return true,
            }
        }
    }
    false
}

/// The methods of the traits `function` bounds its type parameters by, as what it is handed at
/// `arguments` implements each: those with no type parameter of their own, which alone say here
/// what they are called at.
fn bound_methods<'tcx>(
    tcx: TyCtxt<'tcx>,
    function: DefId,
    arguments: GenericArgsRef<'tcx>,
) -> Vec<Instance<'tcx>> {
    let mut methods = Vec::new();
    for clause in tcx.param_env(function).caller_bounds() {
        let Some(bound) = clause.as_trait_clause() else {
            continue;
        };
        let bound = tcx.instantiate_bound_regions_with_erased(bound).trait_ref;
        let Ok(bound) = tcx.try_normalize_erasing_regions(
            TypingEnv::fully_monomorphized(),
            EarlyBinder::bind(tcx, bound).instantiate(tcx, arguments),
        ) else {
            continue;
        };
        // An alias of traits, as `Thin`, declares nothing of its own.
        if tcx.is_trait_alias(bound.def_id) {
            continue;
        }
        for method in tcx.associated_item_def_ids(bound.def_id) {
            if !tcx.def_kind(*method).is_fn_like()
                || tcx.generics_of(*method).own_requires_monomorphization()
            {
                continue;
            }
            // Only the lifetimes a method declares are left to it.
            let handed = GenericArgs::for_item(tcx, *method, |param, _| {
                bound
                    .args
                    .get(param.index as usize)
                    .copied()
                    .unwrap_or_else(|| tcx.lifetimes.re_erased.into())
            });
            // A method whose own bounds the type does not meet is never called of it.
            if !tcx.instantiate_and_check_impossible_clauses((*method, handed)) {
                methods.extend(resolved(
                    tcx,
                    TypingEnv::fully_monomorphized(),
                    *method,
                    handed,
                ));
            }
        }
    }
    methods
}

/// The function `function` at `arguments` is, where rustc can tell.
fn resolved<'tcx>(
    tcx: TyCtxt<'tcx>,
    typing_env: TypingEnv<'tcx>,
    function: DefId,
    arguments: GenericArgsRef<'tcx>,
) -> Option<Instance<'tcx>> {
    let arguments = tcx.erase_and_anonymize_regions(arguments);
    // None where rustc cannot tell which function it is, which its caller counts as reading.
    Instance::try_resolve(tcx, typing_env, function, arguments)
        .ok()
        .flatten()
}

/// Whether `body` casts a pointer to an integer or compares two pointers.
fn makes_addresses<'tcx>(body: &Body<'tcx>, tcx: TyCtxt<'tcx>) -> bool {
    body.basic_blocks
        .iter()
        .flat_map(|block| &block.statements)
        .any(|statement| match &statement.kind {
            StatementKind::Assign(assigned) => match &assigned.1 {
                Rvalue::Cast(CastKind::PointerExposeProvenance, _, _) => true,
                Rvalue::BinaryOp(
                    BinOp::Eq
                    | BinOp::Ne
                    | BinOp::Lt
                    | BinOp::Le
                    | BinOp::Gt
                    | BinOp::Ge
                    | BinOp::Cmp,
                    operands,
                ) => operands.0.ty(body, tcx).is_raw_ptr(),
                _ => false,
            },
            _ => false,
        })
}

/// The type of what each call of `body` calls, as the body writes it: a function's item, or a
/// function pointer.
fn callees<'body, 'tcx>(
    body: &'body Body<'tcx>,
    tcx: TyCtxt<'tcx>,
) -> impl Iterator<Item = Ty<'tcx>> + 'body {
    body.basic_blocks.iter().filter_map(move |block| {
        let TerminatorKind::Call { func, .. } = &block.terminator.as_ref()?.kind else {
            return None;
        };
        Some(func.ty(body, tcx))
    })
}

/// Whether `function` is the standard library's.
fn standard(tcx: TyCtxt<'_>, function: DefId) -> bool {
    matches!(
        tcx.crate_name(function.krate).as_str(),
        "core" | "alloc" | "std"
    )
}

/// Whether `function`, the standard library's, gives a pointer's address or relates two.
fn gives_address(tcx: TyCtxt<'_>, function: DefId) -> bool {
    let path = std_key(tcx, function);
    path.starts_with("core::ptr::")
        && path
            .rsplit("::")
            .next()
            .is_some_and(|last| ADDRESS_FUNCTIONS.contains(&last))
}
