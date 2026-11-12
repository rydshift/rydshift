//! The cells written once and the lazy cells (`OnceFunction`), each a function of the runtime's
//! `OnceCell`, `OnceLock`, `LazyCell` or `LazyLock` namespace. A `&mut` of what one holds is a
//! reference object for a value-like type and the object itself otherwise.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::once::OnceFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

/// The namespace of the cell a function is of, and what the cell holds.
struct Held<'ty> {
    namespace: RuntimeValue,
    value: Option<&'ty Type>,
}

fn held(ty: &Type) -> Option<Held<'_>> {
    let Type::Std(standard, arguments) = ty.peel_references() else {
        return None;
    };
    let namespace = once_namespace(*standard)?;
    Some(Held {
        namespace,
        value: arguments.first(),
    })
}

impl<'a> TsCodegen<'_, 'a> {
    /// `function` handed `values`, of the cell its receiver is or, for a constructor, it makes.
    pub(crate) fn once_call(
        &self,
        function: OnceFunction,
        arguments: &[&Expression],
        output: &Type,
        mut values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let makes = matches!(function, OnceFunction::New | OnceFunction::LazyNew);
        let cell = if makes {
            Some(output)
        } else {
            arguments.first().map(|receiver| &receiver.ty)
        };
        let Some(cell) = cell.and_then(held) else {
            return self.rejected(
                span,
                "rydshift: a function of a cell written once, of what is no such cell",
            );
        };
        let boxed = cell
            .value
            .is_some_and(|value| self.reference_is_boxed(value));
        let by_reference = |reference: &'static str, object: &'static str| {
            if boxed { reference } else { object }
        };
        let member = match function {
            OnceFunction::New | OnceFunction::LazyNew => "new",
            OnceFunction::Get | OnceFunction::LazyGet => "get",
            OnceFunction::GetMut | OnceFunction::LazyGetMut => by_reference("getMutRef", "getMut"),
            OnceFunction::Set => "set",
            OnceFunction::GetOrInit => "getOrInit",
            OnceFunction::GetMutOrInit => by_reference("getMutOrInitRef", "getMutOrInit"),
            OnceFunction::Take => "take",
            OnceFunction::IntoInner | OnceFunction::LazyIntoInner => "intoInner",
            OnceFunction::LazyForce => "force",
            OnceFunction::LazyForceMut => by_reference("forceMutRef", "forceMut"),
        };
        // What initializes a cell drops what its closure made where the closure initialized it
        // first, and the closure where the cell holds a value.
        if matches!(
            function,
            OnceFunction::GetOrInit | OnceFunction::GetMutOrInit
        ) {
            let closure = arguments.get(1).map(|make| &make.ty);
            values.extend(self.trailing_optional(vec![
                cell.value.and_then(|value| self.drop_function(value)),
                closure.and_then(|make| self.drop_function(make)),
            ]));
        }
        self.js
            .call(self.runtime_member(cell.namespace, member), values)
    }
}

/// The runtime's namespace of a cell written once or a lazy cell.
pub(crate) fn once_namespace(standard: StdType) -> Option<RuntimeValue> {
    const CELLS: [(StdType, RuntimeValue); 4] = [
        (StdType::OnceCell, RuntimeValue::OnceCell),
        (StdType::OnceLock, RuntimeValue::OnceLock),
        (StdType::LazyCell, RuntimeValue::LazyCell),
        (StdType::LazyLock, RuntimeValue::LazyLock),
    ];
    CELLS
        .into_iter()
        .find(|(cell, _)| *cell == standard)
        .map(|(_, namespace)| namespace)
}
