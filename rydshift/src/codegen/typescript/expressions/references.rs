//! Symbols one generated module references from another.

use std::collections::BTreeSet;

use crate::ir::body::{Block, Body, Statement};
use crate::ir::call::TraitId;
use crate::ir::call::{CallItem, Proof, ProofSource};
use crate::ir::expression::{Expression, ExpressionKind, MatchArm};
use crate::ir::item::{Code, Item};
use crate::ir::pattern::{BindingRead, Pattern};
use crate::ir::symbol::SymbolId;
use crate::ir::types::{AssociatedTypeId, Type};

pub(in crate::codegen::typescript) fn item_symbols(item: &Item, symbols: &mut BTreeSet<SymbolId>) {
    match item {
        Item::Adt(adt) => {
            for variant in adt.fields().into_iter().flat_map(|fields| &fields.variants) {
                for field in &variant.fields {
                    type_symbols(&field.ty, symbols);
                }
            }
        }
        Item::TypeAlias(alias) => type_symbols(&alias.ty, symbols),
        Item::Constant(constant) => {
            type_symbols(&constant.ty, symbols);
            expression_symbols(&constant.value, symbols);
        }
        Item::Function(function) => {
            function_symbols(function, symbols);
        }
        Item::Trait(trait_item) => {
            for supertrait in &trait_item.supertraits {
                type_symbols(&supertrait.self_ty, symbols);
                for argument in &supertrait.arguments {
                    type_symbols(argument, symbols);
                }
            }
            for method in &trait_item.methods {
                if let Some(function) = &method.default {
                    function_symbols(function, symbols);
                }
            }
        }
        Item::Impl(implementation) => {
            type_symbols(&implementation.self_ty, symbols);
            for function in &implementation.functions {
                function_symbols(function, symbols);
            }
            for constant in &implementation.associated_constants {
                type_symbols(&constant.ty, symbols);
                expression_symbols(&constant.value, symbols);
            }
            for associated in &implementation.associated_types {
                type_symbols(&associated.ty, symbols);
                for proof in &associated.proofs {
                    proof_symbols(proof, symbols);
                }
            }
            for proof in &implementation.copy_parts {
                proof_symbols(proof, symbols);
            }
        }
    }
}

pub(in crate::codegen::typescript) fn function_symbols(
    function: &crate::ir::item::Function,
    symbols: &mut BTreeSet<SymbolId>,
) {
    type_symbols(&function.output, symbols);
    match &function.code {
        Code::Body { params, body } => {
            for param in params {
                type_symbols(&param.ty, symbols);
                if let Some(pattern) = &param.pattern {
                    pattern_symbols(pattern, symbols);
                }
            }
            body_symbols(body, symbols);
        }
        Code::Island(island) => {
            for param in &island.params {
                type_symbols(&param.ty, symbols);
            }
        }
    }
}

fn body_symbols(body: &Body, symbols: &mut BTreeSet<SymbolId>) {
    for local in &body.locals {
        type_symbols(&local.ty, symbols);
    }
    expression_symbols(&body.value, symbols);
}

fn block_symbols(block: &Block, symbols: &mut BTreeSet<SymbolId>) {
    for statement in &block.statements {
        match statement {
            Statement::Expression(expression) => expression_symbols(expression, symbols),
            Statement::Let {
                pattern,
                initializer,
                otherwise,
            } => {
                pattern_symbols(pattern, symbols);
                if let Some(initializer) = initializer {
                    expression_symbols(initializer, symbols);
                }
                if let Some(otherwise) = otherwise {
                    block_symbols(otherwise, symbols);
                }
            }
        }
    }
    if let Some(tail) = &block.tail {
        expression_symbols(tail, symbols);
    }
}

fn expression_symbols(expression: &Expression, symbols: &mut BTreeSet<SymbolId>) {
    type_symbols(&expression.ty, symbols);
    match &expression.kind {
        ExpressionKind::Literal(_) | ExpressionKind::Local(_) | ExpressionKind::StdFunction(_) => {}
        ExpressionKind::TraitFunction { proof, own, .. } => {
            proof_symbols(proof, symbols);
            for own in &own.proofs {
                proof_symbols(own, symbols);
            }
        }
        ExpressionKind::Item(symbol)
        | ExpressionKind::Static(symbol)
        | ExpressionKind::StaticMut(symbol) => {
            symbols.insert(*symbol);
        }
        ExpressionKind::Function(call) => {
            if let CallItem::Function(symbol) = &call.item {
                symbols.insert(*symbol);
            }
            for proof in &call.proofs {
                proof_symbols(proof, symbols);
            }
        }
        ExpressionKind::Constructor { symbol, .. } => {
            symbols.insert(*symbol);
        }
        ExpressionKind::Constant {
            symbol,
            proof,
            bound_parts,
            ..
        } => {
            symbols.insert(*symbol);
            if let Some(proof) = proof {
                proof_symbols(proof, symbols);
            }
            proofs_symbols(bound_parts, symbols);
        }
        ExpressionKind::Unary { operand, .. }
        | ExpressionKind::Cast(operand)
        | ExpressionKind::Coerce { operand, .. }
        | ExpressionKind::Deref(operand) => expression_symbols(operand, symbols),
        ExpressionKind::Copy {
            operand,
            bound_parts,
        } => {
            expression_symbols(operand, symbols);
            proofs_symbols(bound_parts, symbols);
        }
        ExpressionKind::Try {
            operand,
            error_conversion,
        } => {
            expression_symbols(operand, symbols);
            if let Some(conversion) = error_conversion {
                proof_symbols(conversion, symbols);
            }
        }
        ExpressionKind::Binary {
            lhs, rhs, proof, ..
        } => {
            expression_symbols(lhs, symbols);
            expression_symbols(rhs, symbols);
            if let Some(proof) = proof {
                proof_symbols(proof, symbols);
            }
        }
        ExpressionKind::Logical { lhs, rhs, .. }
        | ExpressionKind::Assign {
            target: lhs,
            value: rhs,
        }
        | ExpressionKind::AssignOp {
            target: lhs,
            value: rhs,
            ..
        } => {
            expression_symbols(lhs, symbols);
            expression_symbols(rhs, symbols);
        }
        ExpressionKind::Let { scrutinee, pattern } => {
            expression_symbols(scrutinee, symbols);
            pattern_symbols(pattern, symbols);
        }
        ExpressionKind::Call { call, arguments } => {
            if let CallItem::Function(symbol) = &call.item {
                symbols.insert(*symbol);
            }
            for proof in &call.proofs {
                proof_symbols(proof, symbols);
            }
            expressions_symbols(arguments, symbols);
        }
        ExpressionKind::CallValue {
            callee, arguments, ..
        } => {
            expression_symbols(callee, symbols);
            expressions_symbols(arguments, symbols);
        }
        ExpressionKind::Closure { params, body, .. } => {
            for param in params {
                type_symbols(&param.ty, symbols);
                if let Some(pattern) = &param.pattern {
                    pattern_symbols(pattern, symbols);
                }
            }
            expression_symbols(body, symbols);
        }
        ExpressionKind::Yield(value)
        | ExpressionKind::Scope { value, .. }
        | ExpressionKind::Temporary { value, .. } => expression_symbols(value, symbols),
        ExpressionKind::If {
            condition,
            then,
            otherwise,
            ..
        } => {
            expression_symbols(condition, symbols);
            expression_symbols(then, symbols);
            if let Some(otherwise) = otherwise {
                expression_symbols(otherwise, symbols);
            }
        }
        ExpressionKind::Match { scrutinee, arms } => {
            expression_symbols(scrutinee, symbols);
            for MatchArm {
                pattern,
                guard,
                body,
            } in arms
            {
                pattern_symbols(pattern, symbols);
                if let Some(guard) = guard {
                    expression_symbols(guard, symbols);
                }
                expression_symbols(body, symbols);
            }
        }
        ExpressionKind::For {
            pattern,
            iterable,
            body,
            iterator,
            ..
        } => {
            pattern_symbols(pattern, symbols);
            expression_symbols(iterable, symbols);
            expression_symbols(body, symbols);
            if let Some(proof) = iterator {
                proof_symbols(proof, symbols);
            }
        }
        ExpressionKind::Loop { body, .. } | ExpressionKind::Labelled { body, .. } => {
            expression_symbols(body, symbols)
        }
        ExpressionKind::Break { value, .. } | ExpressionKind::Return(value) => {
            if let Some(value) = value {
                expression_symbols(value, symbols);
            }
        }
        ExpressionKind::Continue { .. } => {}
        ExpressionKind::Block(block) => block_symbols(block, symbols),
        ExpressionKind::Borrow { place, .. } => expression_symbols(place, symbols),
        ExpressionKind::Tuple(fields) | ExpressionKind::Array(fields) => {
            expressions_symbols(fields, symbols);
        }
        ExpressionKind::Repeat {
            value, bound_parts, ..
        } => {
            expression_symbols(value, symbols);
            proofs_symbols(bound_parts, symbols);
        }
        ExpressionKind::Adt {
            symbol,
            fields,
            base,
            bound_parts,
            ..
        } => {
            symbols.insert(*symbol);
            for (_, field) in fields {
                expression_symbols(field, symbols);
            }
            if let Some(base) = base {
                expression_symbols(base, symbols);
            }
            proofs_symbols(bound_parts, symbols);
        }
        ExpressionKind::StdAdt { fields, .. } => expressions_symbols(fields, symbols),
        ExpressionKind::Range { start, end } => {
            expression_symbols(start, symbols);
            expression_symbols(end, symbols);
        }
        ExpressionKind::Index {
            base,
            index,
            proof,
            mutable,
        } => {
            expression_symbols(base, symbols);
            expression_symbols(index, symbols);
            proof_symbols(proof, symbols);
            if let Some(mutable) = mutable {
                proof_symbols(mutable, symbols);
            }
        }
        ExpressionKind::TupleField { base, .. } => expression_symbols(base, symbols),
        ExpressionKind::Field { base, symbol, .. } => {
            symbols.insert(*symbol);
            expression_symbols(base, symbols);
        }
        ExpressionKind::StdField { base, .. } => expression_symbols(base, symbols),
        ExpressionKind::FormatArguments { arguments, .. } => {
            expression_symbols(arguments, symbols);
        }
    }
}

fn proofs_symbols(proofs: &[Proof], symbols: &mut BTreeSet<SymbolId>) {
    for proof in proofs {
        proof_symbols(proof, symbols);
    }
}

fn proof_symbols(proof: &Proof, symbols: &mut BTreeSet<SymbolId>) {
    match &proof.source {
        ProofSource::Local(symbol) => {
            symbols.insert(*symbol);
        }
        ProofSource::AssociatedTypeBound { source, .. } => proof_symbols(source, symbols),
        ProofSource::Standard
        | ProofSource::Builtin
        | ProofSource::EnclosingBound { .. }
        | ProofSource::Vtable { .. }
        | ProofSource::TypeName(_) => {}
    }
    for nested in proof.nested.iter().chain(&proof.supertraits) {
        proof_symbols(nested, symbols);
    }
}

fn expressions_symbols(expressions: &[Expression], symbols: &mut BTreeSet<SymbolId>) {
    for expression in expressions {
        expression_symbols(expression, symbols);
    }
}

fn pattern_symbols(pattern: &Pattern, symbols: &mut BTreeSet<SymbolId>) {
    match pattern {
        Pattern::Wildcard | Pattern::Literal { .. } | Pattern::Range { .. } => {}
        Pattern::Binding { read, .. } => binding_read_symbols(read, symbols),
        Pattern::BindingAt { read, pattern, .. } => {
            binding_read_symbols(read, symbols);
            pattern_symbols(pattern, symbols);
        }
        // Dereference patterns are transparent to symbol collection.
        Pattern::Deref { pattern, .. } => pattern_symbols(pattern, symbols),
        Pattern::Or(patterns) => {
            for pattern in patterns {
                pattern_symbols(pattern, symbols);
            }
        }
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            for (_, pattern) in fields {
                pattern_symbols(pattern, symbols);
            }
            if let Pattern::Adt { symbol, .. } = pattern {
                symbols.insert(*symbol);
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

fn binding_read_symbols(read: &BindingRead, symbols: &mut BTreeSet<SymbolId>) {
    match read {
        BindingRead::Move => {}
        BindingRead::Copy { bound_parts, .. } => proofs_symbols(bound_parts, symbols),
    }
}

fn type_symbols(ty: &Type, symbols: &mut BTreeSet<SymbolId>) {
    match ty {
        Type::Reference { pointee, .. } | Type::Slice(pointee) => type_symbols(pointee, symbols),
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
        Type::Adt(symbol, arguments) => {
            symbols.insert(*symbol);
            for argument in arguments {
                type_symbols(argument, symbols);
            }
        }
        Type::TraitObject(object) => {
            if let TraitId::User(symbol) = object.trait_id {
                symbols.insert(symbol);
            }
            for (_, associated) in &object.associated {
                type_symbols(associated, symbols);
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
            for argument in &trait_ref.arguments {
                type_symbols(argument, symbols);
            }
            if let AssociatedTypeId::User(symbol) = associated {
                symbols.insert(*symbol);
            }
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Host(_) => {}
    }
}
