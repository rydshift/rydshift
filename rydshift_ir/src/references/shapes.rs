//! The items the shapes of the IR name: the types a pattern matches against and the types
//! an item or a value has.

use super::{References, proofs_symbols};
use crate::call::TraitId;
use crate::pattern::{BindingRead, Pattern};
use crate::types::{AssociatedTypeId, ObjectBinding, Type};

pub(super) fn pattern_symbols(pattern: &Pattern, symbols: &mut dyn References) {
    match pattern {
        Pattern::Wildcard | Pattern::Never | Pattern::Literal { .. } | Pattern::Range { .. } => {}
        Pattern::Binding { read, .. } => binding_read_symbols(read, symbols),
        Pattern::BindingAt { read, pattern, .. } => {
            binding_read_symbols(read, symbols);
            pattern_symbols(pattern, symbols);
        }
        // Dereference patterns are transparent to symbol collection.
        Pattern::Deref { pattern, .. } => pattern_symbols(pattern, symbols),
        // A deref pattern names the `deref` it calls, and what that gives a reference to.
        Pattern::DerefCall {
            call,
            target,
            pattern,
            ..
        } => {
            super::expression_symbols(call, symbols);
            type_symbols(target, symbols);
            pattern_symbols(pattern, symbols);
        }
        Pattern::Or {
            alternatives: patterns,
            ..
        } => {
            for pattern in patterns {
                pattern_symbols(pattern, symbols);
            }
        }
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            for (_, pattern) in fields {
                pattern_symbols(pattern, symbols);
            }
            if let Pattern::Adt { symbol, .. } = pattern {
                symbols.symbol(*symbol);
            }
        }
        Pattern::Slice {
            kind: _,
            prefix,
            rest,
            suffix,
        } => {
            for pattern in prefix.iter().chain(suffix) {
                pattern_symbols(pattern, symbols);
            }
            if let Some(rest) = rest {
                pattern_symbols(&rest.pattern, symbols);
            }
        }
    }
}

fn binding_read_symbols(read: &BindingRead, symbols: &mut dyn References) {
    match read {
        BindingRead::Move
        | BindingRead::Relocated(_)
        | BindingRead::Shared
        | BindingRead::Mutable => {}
        BindingRead::Copy { bound_parts, .. } => proofs_symbols(bound_parts, symbols),
    }
}

pub fn type_symbols(ty: &Type, symbols: &mut dyn References) {
    symbols.ty(ty);
    match ty {
        Type::Reference { pointee, .. }
        | Type::RawPointer { pointee, .. }
        | Type::Slice(pointee) => type_symbols(pointee, symbols),
        Type::Tuple(fields) => {
            for field in fields {
                type_symbols(field, symbols);
            }
        }
        Type::Array { element, .. } => type_symbols(element, symbols),
        Type::Function { params, output, .. } => {
            for param in params {
                type_symbols(param, symbols);
            }
            type_symbols(output, symbols);
        }
        Type::Adt(symbol, arguments, _) => {
            symbols.symbol(*symbol);
            for argument in arguments {
                type_symbols(argument, symbols);
            }
        }
        Type::TraitObject(object) => {
            if let TraitId::User(symbol) = object.trait_id {
                symbols.symbol(symbol);
            }
            for argument in object.types() {
                type_symbols(argument, symbols);
            }
            for named in object.associated.iter().flat_map(ObjectBinding::types) {
                type_symbols(named, symbols);
            }
        }
        Type::Std(_, arguments) => {
            for argument in arguments {
                type_symbols(argument, symbols);
            }
        }
        Type::Projection {
            trait_ref,
            associated,
        } => {
            type_symbols(&trait_ref.self_ty, symbols);
            for argument in trait_ref.types() {
                type_symbols(argument, symbols);
            }
            if let AssociatedTypeId::User(symbol) = associated {
                symbols.symbol(*symbol);
            }
        }
        Type::Host(host) => {
            for argument in host.arguments() {
                type_symbols(argument, symbols);
            }
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_) => {}
    }
}
