//! The items an item of the IR names: by calling, building, matching or reading them, by
//! naming their types, and through the impls its proofs select.

use std::collections::BTreeSet;

use crate::body::{Block, Body, Statement};
use crate::call::{Call, CallItem, TraitId, TraitMethodId};
use crate::coercion::CoercionKind;
use crate::expression::{ClosureKind, Expression, ExpressionKind, MatchArm};
use crate::item::{Code, Item};
use crate::symbol::SymbolId;

pub mod coercions;
pub mod proofs;
pub mod shapes;

use self::coercions::coercion_symbols;
use self::proofs::{proof_symbols, proofs_symbols};

use shapes::{pattern_symbols, type_symbols};

/// What a walk of the IR reports: each item it names, and each call it makes.
pub trait References {
    fn symbol(&mut self, symbol: SymbolId);

    fn call(&mut self, _call: &Call) {}

    /// `method`, of a trait, is called of whichever impl a proof selects, or made a value.
    fn trait_method(&mut self, _method: SymbolId) {}

    /// `call` names a function as a value, of what it is called at.
    fn function_value(&mut self, _call: &Call) {}

    /// A value is made a trait object a worker's message can copy.
    fn object_copied(&mut self) {}

    /// A function of the standard library is made a value.
    fn standard_function_value(&mut self) {}

    /// `operand`, a function or a closure, made the function pointer `pointer`, with the worker
    /// entry of a pointer a worker is spawned with.
    fn reified(
        &mut self,
        _operand: &Expression,
        _pointer: &crate::types::Type,
        _worker: Option<&crate::host::web::workers::WorkerFunction>,
    ) {
    }

    /// The walk enters the function `symbol`, whose body declares the locals of what follows.
    fn function(&mut self, _symbol: SymbolId) {}

    /// `closure`, a closure expression, is made.
    fn closure(&mut self, _closure: &Expression) {}

    /// A constructor of a struct or an enum's variant, or a method of a trait, is made a value.
    fn made_value(&mut self) {}

    /// `value`, a function, a constructor or a trait's method, is made a value.
    fn value_made(&mut self, _value: &Expression) {}
}

impl References for BTreeSet<SymbolId> {
    fn symbol(&mut self, symbol: SymbolId) {
        self.insert(symbol);
    }
}

pub fn item_symbols(item: &Item, symbols: &mut dyn References) {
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
            expression_symbols(&constant.body.value, symbols);
        }
        Item::Function(function) => {
            function_symbols(function, symbols);
        }
        Item::Trait(trait_item) => {
            for supertrait in &trait_item.supertraits {
                type_symbols(&supertrait.self_ty, symbols);
                for argument in supertrait.types() {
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
            // A witness of an impl conforms to its trait's protocol, which it needs.
            if let Some(trait_ref) = &implementation.trait_ref {
                if let TraitId::User(symbol) = trait_ref.trait_id {
                    symbols.symbol(symbol);
                }
                for argument in trait_ref.types() {
                    type_symbols(argument, symbols);
                }
            }
            for function in &implementation.functions {
                function_symbols(function, symbols);
            }
            for constant in &implementation.associated_constants {
                type_symbols(&constant.ty, symbols);
                expression_symbols(&constant.body.value, symbols);
            }
            for associated in &implementation.associated_types {
                type_symbols(&associated.ty, symbols);
                for proof in &associated.proofs {
                    proof_symbols(proof, symbols);
                }
            }
            for proof in implementation
                .copy_parts
                .iter()
                .chain(&implementation.given)
            {
                proof_symbols(proof, symbols);
            }
        }
    }
}

pub fn function_symbols(function: &crate::item::Function, symbols: &mut dyn References) {
    symbols.function(function.symbol);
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

fn body_symbols(body: &Body, symbols: &mut dyn References) {
    for local in &body.locals {
        type_symbols(&local.ty, symbols);
    }
    expression_symbols(&body.value, symbols);
}

fn block_symbols(block: &Block, symbols: &mut dyn References) {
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

pub fn expression_symbols(expression: &Expression, symbols: &mut dyn References) {
    type_symbols(&expression.ty, symbols);
    match &expression.kind {
        ExpressionKind::Literal(_) | ExpressionKind::Local(_) => {}
        ExpressionKind::TraitFunction {
            method, proof, own, ..
        } => {
            symbols.trait_method(*method);
            symbols.made_value();
            symbols.value_made(expression);
            proof_symbols(proof, symbols);
            for own in &own.proofs {
                proof_symbols(own, symbols);
            }
        }
        ExpressionKind::Item(symbol)
        | ExpressionKind::Static(symbol)
        | ExpressionKind::StaticMut(symbol) => {
            symbols.symbol(*symbol);
        }
        ExpressionKind::Function(call) => {
            symbols.call(call);
            symbols.function_value(call);
            symbols.value_made(expression);
            call_item_symbols(&call.item, symbols);
            for proof in &call.proofs {
                proof_symbols(proof, symbols);
            }
        }
        ExpressionKind::Constructor {
            symbol, destructor, ..
        } => {
            symbols.made_value();
            symbols.value_made(expression);
            symbols.symbol(*symbol);
            if let Some(destructor) = destructor {
                proofs_symbols(&destructor.proofs, symbols);
            }
        }
        ExpressionKind::Constant {
            symbol,
            proof,
            bound_parts,
            ..
        } => {
            symbols.symbol(*symbol);
            if let Some(proof) = proof {
                proof_symbols(proof, symbols);
            }
            proofs_symbols(bound_parts, symbols);
        }
        ExpressionKind::Unary { operand, .. }
        | ExpressionKind::Cast(operand)
        | ExpressionKind::Deref(operand) => expression_symbols(operand, symbols),
        ExpressionKind::Coerce { kind, operand } => {
            expression_symbols(operand, symbols);
            coercion_symbols(kind, symbols);
            if let CoercionKind::ReifyFunctionPointer { worker }
            | CoercionKind::ClosureFunctionPointer { worker } = kind
            {
                symbols.reified(operand, &expression.ty, worker.as_deref());
            }
            if let CoercionKind::ClosureFunctionPointer { .. } = kind {
                symbols.value_made(expression);
            }
        }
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
            ..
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
            symbols.call(call);
            call_item_symbols(&call.item, symbols);
            // What the call is instantiated at is named where code it hands values of those types
            // spells them.
            for ty in &call.type_arguments {
                type_symbols(ty, symbols);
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
        ExpressionKind::Closure {
            kind,
            params,
            body,
            captures,
            lent,
            clone,
            ..
        } => {
            if *kind == ClosureKind::StandardFunction {
                symbols.standard_function_value();
                symbols.value_made(expression);
            }
            symbols.closure(expression);
            for capture in captures.iter().chain(lent) {
                expression_symbols(&capture.value, symbols);
            }
            if let Some(clone) = clone {
                proofs_symbols(clone, symbols);
            }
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
            item,
            iterable,
            body,
            iterator,
            ..
        } => {
            type_symbols(&item.ty, symbols);
            if let Some(pattern) = &item.pattern {
                pattern_symbols(pattern, symbols);
            }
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
            destructor,
            proofs,
            ..
        } => {
            symbols.symbol(*symbol);
            for (_, field) in fields {
                expression_symbols(field, symbols);
            }
            if let Some(base) = base {
                expression_symbols(base, symbols);
            }
            proofs_symbols(bound_parts, symbols);
            proofs_symbols(proofs, symbols);
            if let Some(destructor) = destructor {
                proofs_symbols(&destructor.proofs, symbols);
            }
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
            ..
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
            symbols.symbol(*symbol);
            expression_symbols(base, symbols);
        }
        ExpressionKind::StdField { base, .. } => expression_symbols(base, symbols),
        ExpressionKind::FormatArguments { arguments, .. } => {
            expression_symbols(arguments, symbols);
        }
        ExpressionKind::IntegerCrossing { value, .. } => expression_symbols(value, symbols),
    }
}

fn expressions_symbols(expressions: &[Expression], symbols: &mut dyn References) {
    for expression in expressions {
        expression_symbols(expression, symbols);
    }
}

/// What a call's item names: the function it calls. A worker it spawns runs the function value
/// it is handed, which names its function where it became a value.
fn call_item_symbols(item: &CallItem, symbols: &mut dyn References) {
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
