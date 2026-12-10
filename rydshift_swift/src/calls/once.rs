//! The cells written once and the lazy cells (`OnceFunction`): the runtime's `OnceCell` and
//! `LazyCell`, each made with the kind it is, `Cell` or `Lock`. What makes a cell's value is a
//! `CellMaker` the cell owns, which drops it where it is never called; a `&mut` of what one holds
//! is a `MutRef`, or the object itself where it is one of the runtime's.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::once::OnceFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::cells::held;
use crate::body::Lowering;
use crate::runtime::MODULE;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::changed_in_place;

/// The kind a cell of `standard` is made with, where it is a cell written once or a lazy one.
fn kind_of(standard: StdType) -> Option<&'static str> {
    const CELLS: [(StdType, &str); 4] = [
        (StdType::OnceCell, "cell"),
        (StdType::OnceLock, "lock"),
        (StdType::LazyCell, "cell"),
        (StdType::LazyLock, "lock"),
    ];
    CELLS
        .into_iter()
        .find(|(cell, _)| *cell == standard)
        .map(|(_, kind)| kind)
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn once_call(
        &mut self,
        function: OnceFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let makes = matches!(function, OnceFunction::New | OnceFunction::LazyNew);
        let cell = if makes {
            output
        } else if let Some(receiver) = arguments.first() {
            receiver.ty.peel_references()
        } else {
            self.module.error(
                span,
                "rydshift: a function of a cell written once without the cell",
            );
            return None;
        };
        let Some(kind) = (match cell {
            Type::Std(standard, _) => kind_of(*standard),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Host(_) => None,
        }) else {
            self.module.error(
                span,
                "rydshift: a function of a cell written once, of what is no such cell",
            );
            return None;
        };
        let value_type = held(cell);
        let object = value_type.is_some_and(changed_in_place);
        let by_object = |object_name: &'static str, place_name: &'static str| {
            if object { object_name } else { place_name }
        };
        let mut values = self.own_caller(|lowering| lowering.operands(arguments.iter(), out))?;
        // A closure a cell keeps is held as the cell holds one, and wrapped as its maker.
        if matches!(
            function,
            OnceFunction::LazyNew | OnceFunction::GetOrInit | OnceFunction::GetMutOrInit
        ) {
            let index = usize::from(!makes);
            let (Some(closure), Some(argument)) =
                (values.get(index).cloned(), arguments.get(index))
            else {
                self.module.error(
                    span,
                    "rydshift: a cell's initialization without its closure",
                );
                return None;
            };
            let held_closure = self.closure_held(closure, &argument.ty, span, out)?;
            let maker = SwiftExpression::TypeName(SwiftType::Named {
                path: vec![MODULE.to_owned(), "CellMaker".to_owned()],
                arguments: Vec::new(),
            })
            .call(vec![held_closure]);
            if let Some(slot) = values.get_mut(index) {
                *slot = maker;
            }
        }
        if makes {
            let made = SwiftExpression::TypeName(self.ty(output, span)?);
            let mut handed: Vec<Argument> = values.into_iter().map(Argument::unlabelled).collect();
            handed.push(Argument {
                label: Some("kind".to_owned()),
                value: SwiftExpression::Implicit(kind.to_owned()),
            });
            return Some(made.call_with(handed));
        }
        let mut values = values.into_iter();
        let Some(receiver) = values.next() else {
            self.module.error(
                span,
                "rydshift: a function of a cell written once without the cell",
            );
            return None;
        };
        let mut rest: Vec<SwiftExpression> = values.collect();
        let (name, tried) = match function {
            OnceFunction::New | OnceFunction::LazyNew => ("init", false),
            OnceFunction::Get | OnceFunction::LazyGet => ("get", false),
            OnceFunction::GetMut | OnceFunction::LazyGetMut => {
                (by_object("getMutObject", "getMut"), false)
            }
            OnceFunction::Set => ("set", false),
            OnceFunction::GetOrInit => ("getOrInit", true),
            OnceFunction::GetMutOrInit => (by_object("getMutOrInitObject", "getMutOrInit"), true),
            OnceFunction::Take => ("take", false),
            OnceFunction::IntoInner => ("intoInner", false),
            OnceFunction::LazyIntoInner => ("intoInner", true),
            OnceFunction::LazyForce => ("force", true),
            OnceFunction::LazyForceMut => (by_object("forceMutObject", "forceMut"), true),
        };
        // What initializes a cell drops what its closure made where the closure initialized it
        // first.
        if matches!(
            function,
            OnceFunction::GetOrInit | OnceFunction::GetMutOrInit
        ) && let Some(value) = value_type
            && self.module.has_glue(value, span)?
        {
            rest.push(self.module.dropping_closure(value, span)?);
        }
        let made = receiver.member(name).call(rest);
        let made = if tried { made.tried() } else { made };
        self.caller_handed(made, call, span)
    }
}
