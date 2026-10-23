//! Cleanup that runs while a panic unwinds. A destructor that panics then aborts the process,
//! as Rust's do in cleanup, so every `finally` the back end writes runs its statements through
//! the runtime's `unwinding` when a panic is passing through it.

use oxc_ast::ast::{BinaryOperator, Statement};

use super::TsCodegen;
use crate::codegen::typescript::runtime::RuntimeValue;
use crate::translation::Panics;

impl<'a> TsCodegen<'_, 'a> {
    /// What tells the runtime that a panic ends the process where it is, which every module
    /// says: the runtime is the program's, and any module of it may be the first one loaded.
    pub(in crate::codegen::typescript) fn panic_strategy(&self) -> Option<Statement<'a>> {
        let strategy = match self.krate.program.panics {
            Panics::Throw => return None,
            Panics::Abort => RuntimeValue::AbortOnPanic,
            Panics::ImmediateAbort => RuntimeValue::AbortImmediatelyOnPanic,
        };
        Some(
            self.js
                .expr_stmt(self.js.call(self.runtime(strategy), Vec::new())),
        )
    }

    /// `try { body } finally { finalizer }`: on a normal exit, a `return` or a `break` the
    /// finalizer runs as written; when the body throws, it runs through `unwinding`.
    pub(in crate::codegen::typescript) fn cleanup(
        &self,
        body: Vec<Statement<'a>>,
        finalizer: Vec<Statement<'a>>,
    ) -> Statement<'a> {
        let js = &self.js;
        let finalizer = self.continuing(finalizer);
        let thrown = self.temp("thrown");
        let unwound = self.temp("unwound");
        let unwinding = js.call(
            self.runtime(RuntimeValue::Unwinding),
            [
                js.ident(&thrown),
                js.arrow(Vec::new(), None, js.copy_statements(&finalizer)),
            ],
        );
        let handler = vec![
            js.expr_stmt(js.assign(js.target_ident(&unwound), js.bool(true))),
            js.expr_stmt(unwinding),
            js.throw_stmt(js.ident(&thrown)),
        ];
        let normal = vec![js.if_stmt(js.not(js.ident(&unwound)), finalizer, None)];
        js.block(vec![
            js.let_decl(&unwound, None, Some(js.bool(false)), false),
            js.try_catch_finally(body, &thrown, handler, normal),
        ])
    }

    /// `statements` run in turn, each whatever the ones before it did, as Rust drops the fields
    /// and locals after one whose destructor panicked: the first panic is kept while the rest
    /// run, a second one aborts (`continued`), and the first goes on once all have run.
    pub(in crate::codegen::typescript) fn continuing(
        &self,
        statements: Vec<Statement<'a>>,
    ) -> Vec<Statement<'a>> {
        if statements.len() < 2 {
            return statements;
        }
        let js = &self.js;
        let failure = self.temp("failure");
        let mut sequence = vec![js.let_decl(&failure, Some(js.ty_unknown()), None, false)];
        for statement in statements {
            let error = self.temp("error");
            let continued = js.call(
                self.runtime(RuntimeValue::Continued),
                [js.ident(&failure), js.ident(&error)],
            );
            sequence.push(js.try_catch(
                vec![statement],
                &error,
                vec![js.expr_stmt(js.assign(js.target_ident(&failure), continued))],
            ));
        }
        let failed = js.binary(
            js.ident(&failure),
            BinaryOperator::StrictInequality,
            js.undefined(),
        );
        sequence.push(js.if_stmt(failed, vec![js.throw_stmt(js.ident(&failure))], None));
        sequence
    }
}
