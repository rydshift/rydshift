use super::reads_place_of;
use crate::body::{Block, Statement};
use crate::call::std_methods::{StdTraitMethod, StdTraitMethodName};
use crate::call::{Call, CallItem, TraitId, TraitMethodId};
use crate::coercion::CoercionKind;
use crate::expression::{Capture, ClosureKind, Expression, ExpressionKind};
use crate::generics::{GenericParamId, ParamOwner};
use crate::pattern::{BindingRead, Pattern};
use crate::std_item::StdTrait;
use crate::std_item::item::StdItem;
use crate::std_item::mem::MemFunction;
use crate::symbol::{CrateKey, LocalId, SpanId, SymbolId};
use crate::types::{IntType, Ty, Type};

fn span() -> SpanId {
    SpanId {
        krate: CrateKey(3),
        index: 0,
    }
}

fn expression(kind: ExpressionKind, ty: Type) -> Expression {
    Expression {
        kind,
        ty,
        span: span(),
    }
}

fn reference() -> Type {
    Type::Reference {
        mutable: false,
        pointee: Ty::new(Type::Int(IntType::U32)),
    }
}

/// The reference local `local`, read.
fn local(local: LocalId) -> Expression {
    expression(ExpressionKind::Local(local), reference())
}

/// A pointer made of the reference `operand`.
fn pointer(operand: Expression) -> Expression {
    expression(
        ExpressionKind::Coerce {
            kind: CoercionKind::ReferencePointer { within: None },
            operand: Box::new(operand),
        },
        Type::RawPointer {
            mutable: false,
            pointee: Ty::new(Type::Int(IntType::U32)),
        },
    )
}

fn called(item: CallItem, argument: Expression) -> Expression {
    let mut call = Call::std(StdItem::Mem(MemFunction::Discriminant));
    call.item = item;
    expression(
        ExpressionKind::Call {
            call,
            arguments: vec![argument],
        },
        Type::Bool,
    )
}

#[test]
fn a_pointer_made_of_the_reference_reads_its_place() {
    assert!(reads_place_of(&pointer(local(LocalId(0))), LocalId(0)));
    assert!(!reads_place_of(&pointer(local(LocalId(1))), LocalId(0)));
}

#[test]
fn reading_the_value_through_it_reads_no_place() {
    let read = expression(
        ExpressionKind::Deref(Box::new(local(LocalId(0)))),
        Type::Int(IntType::U32),
    );
    assert!(!reads_place_of(&read, LocalId(0)));
}

#[test]
fn a_local_given_the_reference_reads_its_place_where_a_pointer_is_made_of_it() {
    let block = Block {
        statements: vec![Statement::Let {
            pattern: Pattern::Binding {
                local: LocalId(1),
                read: BindingRead::Move,
            },
            initializer: Some(Box::new(local(LocalId(0)))),
            otherwise: None,
        }],
        tail: Some(Box::new(pointer(local(LocalId(1))))),
    };
    let value = expression(ExpressionKind::Block(block), Type::Unit);
    assert!(reads_place_of(&value, LocalId(0)));
}

#[test]
fn a_function_of_the_program_may_read_it_and_the_standard_library_does_not() {
    let program = called(
        CallItem::Function(SymbolId {
            krate: CrateKey(3),
            index: 4,
        }),
        local(LocalId(0)),
    );
    assert!(reads_place_of(&program, LocalId(0)));
    let standard = called(
        CallItem::Std(StdItem::Mem(MemFunction::Discriminant)),
        local(LocalId(0)),
    );
    assert!(!reads_place_of(&standard, LocalId(0)));
}

#[test]
fn a_standard_trait_method_of_a_generic_type_may_read_it_and_of_a_known_one_does_not() {
    let parameter = Type::Parameter(GenericParamId {
        index: 0,
        name: "T".to_owned(),
        is_self: false,
        owner: ParamOwner::Item(SymbolId {
            krate: CrateKey(3),
            index: 5,
        }),
    });
    let method = CallItem::TraitMethod {
        trait_id: TraitId::Std(StdTrait::Deref),
        method: TraitMethodId::Std(StdTraitMethod {
            trait_id: StdTrait::Deref,
            method: StdTraitMethodName::Deref,
        }),
    };
    let generic = expression(
        ExpressionKind::Local(LocalId(0)),
        Type::Reference {
            mutable: false,
            pointee: Ty::new(parameter),
        },
    );
    assert!(reads_place_of(&called(method.clone(), generic), LocalId(0)));
    assert!(!reads_place_of(
        &called(method, local(LocalId(0))),
        LocalId(0)
    ));
}

#[test]
fn borrowing_the_reference_itself_may_read_its_place() {
    let borrowed = expression(
        ExpressionKind::Borrow {
            mutable: false,
            place: Box::new(local(LocalId(0))),
        },
        Type::Reference {
            mutable: false,
            pointee: Ty::new(reference()),
        },
    );
    assert!(reads_place_of(&borrowed, LocalId(0)));
}

/// A closure that borrows what the reference refers to reads it through a local of its own.
fn lending_closure(body: Expression) -> Expression {
    let referred = expression(
        ExpressionKind::Deref(Box::new(local(LocalId(0)))),
        Type::Int(IntType::U32),
    );
    expression(
        ExpressionKind::Closure {
            kind: ClosureKind::Function,
            params: Vec::new(),
            body: Box::new(body),
            captures: Vec::new(),
            lent: vec![Capture {
                local: LocalId(2),
                value: referred,
            }],
            borrowed: Vec::new(),
            clone: None,
        },
        Type::Unit,
    )
}

#[test]
fn a_pointer_a_closure_makes_of_what_it_borrows_through_the_reference_reads_its_place() {
    let read = expression(ExpressionKind::Local(LocalId(2)), Type::Int(IntType::U32));
    let borrowed = expression(
        ExpressionKind::Borrow {
            mutable: false,
            place: Box::new(read.clone()),
        },
        reference(),
    );
    assert!(reads_place_of(
        &lending_closure(pointer(borrowed)),
        LocalId(0)
    ));
    let value = expression(
        ExpressionKind::Copy {
            operand: Box::new(read),
            bound_parts: Vec::new(),
        },
        Type::Int(IntType::U32),
    );
    assert!(!reads_place_of(&lending_closure(value), LocalId(0)));
}
