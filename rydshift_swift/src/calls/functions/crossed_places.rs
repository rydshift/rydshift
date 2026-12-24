//! What a call hands and is given where its function was generated apart from the crate's code, an
//! island's or another crate's, which holds a shared reference inside a value as the value where
//! the crate keeps the place it was made of, or the other way around.

use rydshift_ir::call::CallItem;
use rydshift_ir::expression::Expression;
use rydshift_ir::item::{Code, Function};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::addressed_references::given::{gives_buffer, moved_in};
use crate::items::recast::recast;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::passed::WrittenFor;

/// Which side of a call holds a value as the type it is made of.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Toward {
    Callee,
    Caller,
}

impl Lowering<'_, '_> {
    /// Each of `values`, of `arguments`, as `function` holds what is inside it.
    pub(super) fn handed_apart(
        &mut self,
        values: &mut [SwiftExpression],
        arguments: &[Expression],
        function: &Function,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for ((value, argument), declared) in values
            .iter_mut()
            .zip(arguments)
            .zip(function.parameter_types())
        {
            // Generic code holds a value of its own type parameters as its caller does.
            if declared.mentions_parameters() {
                continue;
            }
            *value = self.apart(
                value.clone(),
                &argument.ty,
                (function, Toward::Callee),
                span,
                out,
            )?;
        }
        Some(())
    }

    /// `given`, what a call of `function` gives as `output`, as the crate holds what is inside it.
    pub(super) fn given_apart(
        &mut self,
        given: SwiftExpression,
        function: &Function,
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if function.output.mentions_parameters() {
            // Generic code gives a reference to a type parameter whose place it does not keep as
            // the value, which a slice is where the caller keeps its place.
            let mut declared = Vec::new();
            function.output.shared_pointees(&mut declared);
            let valued = declared.iter().any(|pointee| {
                matches!(pointee, Type::Parameter(_) | Type::Projection { .. })
                    && !self.module.addressed_pointee(pointee)
            });
            return if valued && !matches!(output, Type::Reference { .. }) {
                self.made_of_values(given, output, span, out)
            } else {
                Some(given)
            };
        }
        self.apart(given, output, (function, Toward::Caller), span, out)
    }

    /// `called`, what a call of `function` gives as `output`: a slice or text generic code gives as
    /// the `MutRef` of a value of its type parameter, as the crate holds it.
    pub(super) fn given_generic(
        &self,
        called: SwiftExpression,
        function: &Function,
        output: &Type,
    ) -> SwiftExpression {
        let declared = &function.output;
        if self.module.keeps_generic_slice(function, declared, output) {
            let kept = Runtime::MutSlice.value().call_labelled("slice", called);
            if self.module.addressed_reference(output) {
                kept
            } else {
                kept.member("shared")
            }
        } else if self.module.gives_generic_text(function, declared, output) {
            called.member("value")
        } else {
            called
        }
    }

    /// `made`, what a call of the standard library's at `span` gives as `output`, as the crate holds
    /// the slices inside it: the runtime gives each it makes itself as the slice, and one it was
    /// handed as it was handed.
    pub(crate) fn given_by_library(
        &mut self,
        made: SwiftExpression,
        output: &Type,
        (item, arguments): (&CallItem, &[Expression]),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if matches!(output, Type::Reference { .. }) || self.placed_getter(span) {
            return Some(made);
        }
        let mut held = Vec::new();
        output.shared_pointees(&mut held);
        held.retain(|pointee| self.module.addressed_slice(pointee));
        // A reader or a writer gives parts of its own buffer, and holds what is moved into it.
        let handed_on = |pointee: &Type| {
            if gives_buffer(item) {
                moved_in(pointee, arguments, output)
            } else {
                self.handed_reference(pointee, arguments, span)
            }
        };
        if held.is_empty() || held.iter().any(handed_on) {
            return Some(made);
        }
        self.made_of_values(made, output, span, out)
    }

    /// `made`, of `output` with each reference inside it as the value, as the crate holds it.
    fn made_of_values(
        &mut self,
        made: SwiftExpression,
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let own = self.ty(output, span)?;
        let plain = self.module.written_for(WrittenFor::Values, || {
            self.module.swift_type(output, Some(span))
        })?;
        if own == plain {
            return Some(made);
        }
        let made = if self.settled(&made) {
            made
        } else {
            self.spill(made, out)
        };
        Some(recast(made.clone(), &plain, &own, &|_, _| false).unwrap_or(made))
    }

    fn apart(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        (function, toward): (&Function, Toward),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let whose = self.module.writer_of(function);
        if whose == WrittenFor::Own {
            return Some(value);
        }
        // How the reference itself is held is the signature's (`signature_ref`).
        let inside = match ty {
            Type::Reference { pointee, .. } if self.module.held_reference(ty) => pointee.as_ref(),
            _ => ty,
        };
        let own = self.ty(inside, span)?;
        // An island's binding holds what is inside a value as the program does, and a reference
        // as its value only at the top of its signature.
        let theirs = if matches!(function.code, Code::Island(_)) {
            self.module
                .island_written(function, || self.module.swift_type(inside, Some(span)))?
        } else {
            self.module
                .written_for(whose, || self.module.swift_type(inside, Some(span)))?
        };
        if own == theirs {
            return Some(value);
        }
        let (from, to) = match toward {
            Toward::Callee => (&own, &theirs),
            Toward::Caller => (&theirs, &own),
        };
        let value = if self.settled(&value) {
            value
        } else {
            // Its type says what an empty row in it is of.
            let name = self.fresh("crossed");
            out.push(Statement::Let {
                name: name.clone(),
                ty: Some(from.clone()),
                value: Some(value),
            });
            SwiftExpression::Name(name)
        };
        let crossed = recast(value, from, to, &|_, _| false);
        if crossed.is_none() {
            self.module.error(
                span,
                "rydshift: a value that holds references whose places the crate keeps, handed to code that keeps none in a shape no conversion is written of",
            );
        }
        crossed
    }
}
