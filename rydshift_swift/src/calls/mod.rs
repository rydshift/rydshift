//! Calls: of the crate's functions, and of the standard library's, by family.

mod clone;
pub(crate) mod fmt;
mod ops;
mod panic;
mod strings;
mod traits;
mod vecs;

use rydshift_ir::call::{Call, CallItem, TraitMethodId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdItem;
use rydshift_ir::std_item::hint::HintFunction;

use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn call(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        match &call.item {
            CallItem::Function(symbol) => {
                if !call.type_arguments.is_empty()
                    || !call.const_arguments.is_empty()
                    || !call.proofs.is_empty()
                {
                    return self
                        .module
                        .unsupported(Some(span), "a call of a generic function");
                }
                let Some(path) = self
                    .module
                    .context
                    .index
                    .path(self.module.context.krate, *symbol)
                else {
                    self.module.error(
                        span,
                        "rydshift: a call of a function the crate does not have",
                    );
                    return None;
                };
                let Some((root, members)) = path.split_first() else {
                    self.module
                        .error(span, "rydshift: a function with no path to it");
                    return None;
                };
                let values = self.operands(arguments.iter(), out)?;
                let callee = members
                    .iter()
                    .fold(SwiftExpression::name(root), |callee, member| {
                        callee.member(member)
                    });
                Some(callee.call(values).tried())
            }
            CallItem::Std(item) => self.std_call(*item, call, arguments, expression, out),
            CallItem::TraitMethod {
                method: TraitMethodId::Std(method),
                ..
            } => self.std_trait_method(*method, call, arguments, span, out),
            CallItem::TraitMethod {
                method: TraitMethodId::User(_),
                ..
            } => self
                .module
                .unsupported(Some(span), "a call of a trait's method"),
            CallItem::Host(_) => self
                .module
                .unsupported(Some(span), "an operation of the platform"),
        }
    }

    fn std_call(
        &mut self,
        item: StdItem,
        call: &'ir Call,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        match item {
            StdItem::Fmt(function) => self.fmt_call(function, call, arguments, span, out),
            StdItem::Panic(function) => self.panic_call(function, call, arguments, span, out),
            StdItem::Hint(HintFunction::BlackBox) => {
                let mut values = self.operands(arguments.iter(), out)?.into_iter();
                let value = values.next();
                if value.is_none() {
                    self.module
                        .error(span, "rydshift: `black_box` without a value");
                }
                value
            }
            StdItem::Clone(function) => self.clone_call(function, call, arguments, span, out),
            StdItem::Ops(function) => self.ops_call(function, call, arguments, span, out),
            StdItem::Cmp(function) => self.cmp_call(function, call, arguments, span, out),
            StdItem::String(function) => self.string_call(function, call, arguments, span, out),
            StdItem::Vec(function) => {
                self.vec_call(function, call, arguments, &expression.ty, span, out)
            }
            StdItem::Any(_)
            | StdItem::Cell(_)
            | StdItem::Char(_)
            | StdItem::Collection(_)
            | StdItem::Duration(_)
            | StdItem::Future(_)
            | StdItem::Iter(_)
            | StdItem::Mem(_)
            | StdItem::Num(_)
            | StdItem::OptionResult(_)
            | StdItem::Range(_)
            | StdItem::Slice(_)
            | StdItem::Library(_)
            | StdItem::CollectionMethod(_) => self
                .module
                .unsupported(Some(span), &format!("the standard library's `{item:?}`")),
        }
    }
}
