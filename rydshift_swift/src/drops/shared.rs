//! The drops of the standard library's pointers and cells: a cell drops what it holds, and an
//! `Rc` gives back its reference, dropping what it holds once none is left.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::runtime::panic_type;
use crate::swift::{Expression, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// What drops `cell`, a `Cell` or a `RefCell` holding a value of `held`.
    pub(super) fn cell_drop(
        &self,
        held: Option<&Type>,
        cell: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        match held {
            Some(held) => self.drop_value(held, cell.member("value"), span),
            None => Some(Vec::new()),
        }
    }

    /// What drops `rc`, an `Rc` of a value of `held`.
    pub(super) fn rc_drop(
        &self,
        held: Option<&Type>,
        rc: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let dropped = match held {
            Some(held) if self.has_glue(held, span)? => vec![Expression::Closure {
                params: vec![("held".to_owned(), self.swift_type(held, Some(span))?)],
                throws: Some(panic_type()),
                output: SwiftType::unit(),
                body: self.drop_value(held, Expression::name("held"), span)?,
            }],
            Some(_) | None => Vec::new(),
        };
        Some(vec![Statement::Expression(
            rc.member("release").call(dropped).tried(),
        )])
    }
}
