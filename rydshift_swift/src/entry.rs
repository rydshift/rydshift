//! The entry of a binary's root file, `@main`, and how what `main` gives ends the process.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::translation::Panics;
use rydshift_ir::{CrateKind, Termination};

use crate::SwiftCodegen;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Declaration, Expression, Function, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// The entry of the root module of a binary, which runs its `main` through the runtime's
    /// `Process` and ends the process by what it gives; nothing for any other module.
    pub(super) fn entry_declaration(&self) -> Option<Option<Declaration>> {
        let CrateKind::Binary { entry: Some(entry) } = &self.context.krate.kind else {
            return Some(None);
        };
        let Some(symbol) = self.context.krate.symbols.get(entry.symbol) else {
            self.error_unplaced("rydshift: a binary entry has no symbol");
            return None;
        };
        if symbol.module != self.module.id {
            return Some(None);
        }
        let Some((_, main)) = self.context.index.function(entry.symbol) else {
            self.error(
                symbol.span,
                "rydshift: a binary entry the crate does not declare",
            );
            return None;
        };
        let report = self.termination_report(&entry.termination, symbol.span)?;
        let run = Expression::Closure {
            params: Vec::new(),
            throws: Some(panic_type()),
            output: self.swift_type(&main.output, Some(symbol.span))?,
            body: vec![Statement::Return(Some(
                Expression::path("crate", &["main"])
                    .call(Vec::new())
                    .tried(),
            ))],
        };
        // A profile that aborts on a panic is the program's: it is set before anything runs.
        let strategy = match self.context.krate.program.panics {
            Panics::Throw => None,
            Panics::Abort => Some("abortOnPanic"),
            Panics::ImmediateAbort => Some("abortImmediatelyOnPanic"),
        };
        let mut body: Vec<Statement> = strategy
            .map(|setting| {
                Statement::Expression(Runtime::Panics.value().member(setting).call(Vec::new()))
            })
            .into_iter()
            .collect();
        body.push(Statement::Expression(
            Runtime::Process
                .value()
                .member("runReporting")
                .call(vec![run, report]),
        ));
        Some(Some(Declaration::Entry(Function {
            name: "main".to_owned(),
            is_static: true,
            generics: Vec::new(),
            params: Vec::new(),
            throws: None,
            output: SwiftType::unit(),
            requirements: Vec::new(),
            body: Some(body),
        })))
    }

    /// What gives the status a value `main` gives ends the process with, by its termination.
    fn termination_report(&self, termination: &Termination, span: SpanId) -> Option<Expression> {
        let process = Runtime::Process.value();
        Some(match termination {
            Termination::Unit => process.member("reportUnit"),
            Termination::ExitCode => process.member("reportExitCode"),
            Termination::Result { ok, error } => process.member("reportResult").call(vec![
                self.termination_report(ok, span)?,
                Expression::Metatype(self.witness_type(error, span)?),
            ]),
        })
    }
}
