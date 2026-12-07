//! What a call's item names.

use crate::call::{Call, CallItem, TraitMethodId};

use super::proofs::{proof_symbols, proofs_symbols};
use super::shapes::type_symbols;
use super::{References, expression_symbols};

/// What `call` names: what it calls, the types it is instantiated at, which code it hands values
/// of those types spells, and the impls its proofs select.
pub fn call_symbols(call: &Call, symbols: &mut dyn References) {
    symbols.call(call);
    call_item_symbols(&call.item, symbols);
    for ty in &call.type_arguments {
        type_symbols(ty, symbols);
    }
    for proof in &call.proofs {
        proof_symbols(proof, symbols);
    }
    // What an impl's own of a provided method is handed, which the call is where one writes it.
    if let Some(provided) = &call.provided {
        proof_symbols(&provided.receiver, symbols);
        for ty in &provided.arguments.type_arguments {
            type_symbols(ty, symbols);
        }
        proofs_symbols(&provided.arguments.proofs, symbols);
        for operand in &provided.operands {
            expression_symbols(operand, symbols);
        }
    }
}

/// What a call's item names: the function it calls. A worker it spawns runs the function value
/// it is handed, which names its function where it became a value.
pub(super) fn call_item_symbols(item: &CallItem, symbols: &mut dyn References) {
    match item {
        CallItem::Function(symbol) => symbols.symbol(*symbol),
        // A worker's messages are decoded with the records of what their collections keep.
        CallItem::Host(host) => match host.as_ref() {
            crate::host::HostCall::Web(call) => {
                for operand in &call.operands {
                    if let crate::host::web::Conversion::Entry(entry) = operand {
                        proofs_symbols(&entry.proofs, symbols);
                    }
                }
            }
            crate::host::HostCall::Swift(_) => {}
        },
        CallItem::TraitMethod {
            method: TraitMethodId::User(method),
            ..
        } => symbols.trait_method(*method),
        CallItem::TraitMethod { .. } | CallItem::Std(_) => {}
    }
}
