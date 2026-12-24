//! What a coercion names: the impl a trait object's vtable is made of, the function a worker runs
//! where a function becomes a value, and what a struct made around what a pointer points at is
//! made of.

use super::proofs::{proof_symbols, proofs_symbols};
use super::shapes::type_symbols;
use super::{References, expression_symbols};
use crate::call::TraitId;
use crate::coercion::CoercionKind;
use crate::host::web::workers::{WorkerFunction, WorkerRuns};

/// A value made a trait object names the impl its vtable is made of.
pub(super) fn coercion_symbols(kind: &CoercionKind, symbols: &mut dyn References) {
    match kind {
        CoercionKind::TraitObject {
            trait_id,
            proof,
            owned,
            copy,
            ..
        } => {
            if let TraitId::User(symbol) = trait_id {
                symbols.symbol(*symbol);
            }
            if let Some(copy) = copy {
                proofs_symbols(&copy.proofs, symbols);
                symbols.object_copied();
            }
            proof_symbols(proof, symbols);
            if let Some(owned) = owned {
                type_symbols(owned, symbols);
            }
        }
        CoercionKind::TraitObjectUpcast { proof } | CoercionKind::RangeBounds { proof } => {
            proof_symbols(proof, symbols);
        }
        CoercionKind::IntoIterator { proof, extensions } => {
            proof_symbols(proof, symbols);
            for extension in extensions {
                proof_symbols(extension, symbols);
            }
        }
        CoercionKind::ReifyFunctionPointer { worker }
        | CoercionKind::ClosureFunctionPointer { worker } => {
            if let Some(worker) = worker {
                worker_symbols(worker, symbols);
            }
        }
        // Each struct made names its type's destructor's bounds, and what its other fields are
        // made of.
        CoercionKind::Wrapping { levels, .. } => {
            for level in levels {
                for (_, other) in &level.others {
                    expression_symbols(other, symbols);
                }
                if let Some(destructor) = &level.destructor {
                    proofs_symbols(&destructor.proofs, symbols);
                }
            }
        }
        CoercionKind::Unsize
        | CoercionKind::ReferencePointer { .. }
        | CoercionKind::PointerReference { .. }
        | CoercionKind::Relocated(_)
        | CoercionKind::UnsafeFunctionPointer
        | CoercionKind::PointerFunction
        | CoercionKind::Tracking
        | CoercionKind::Located { .. }
        | CoercionKind::FunctionTraitObject { .. } => {}
    }
}

/// What a worker function's entries name: the records its messages' collections keep, and at
/// each instance, what it runs and what the enclosing function is handed.
pub fn worker_symbols(worker: &WorkerFunction, symbols: &mut dyn References) {
    for entry in worker.entries() {
        proofs_symbols(&entry.proofs, symbols);
    }
    if let WorkerFunction::Instances(instances) = worker {
        for instance in &instances.instances {
            match &instance.runs {
                WorkerRuns::Function(runs) => {
                    expression_symbols(runs, symbols);
                }
                // The enclosing function is not called: only what its call hands is written.
                WorkerRuns::Closure { enclosing } => {
                    proofs_symbols(&enclosing.proofs, symbols);
                }
            }
        }
    }
}
