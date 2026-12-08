//! The drops of the standard library's pointers, cells, locks and hash tables: a cell or a lock
//! drops what it holds, a lock's error what it would have given, a table its entries, and an `Rc`
//! gives back its reference, dropping what it holds once none is left.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use crate::SwiftCodegen;
use crate::runtime::thrown::panics;
use crate::swift::{Expression, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// What drops `cell`, a `Cell`, a `RefCell`, a `Mutex` or an `RwLock` holding a value of
    /// `held`.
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

    /// What drops `error`, a `PoisonError` holding a value of `held`.
    pub(super) fn poison_drop(
        &self,
        held: Option<&Type>,
        error: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        match held {
            Some(held) => self.drop_value(held, error.member("intoInner").call(Vec::new()), span),
            None => Some(Vec::new()),
        }
    }

    /// What drops `error`, a `TryLockError` of `arguments`: the `PoisonError` it may hold.
    pub(super) fn try_lock_drop(
        &self,
        arguments: &[Type],
        error: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let poisoned = Type::Std(StdType::PoisonError, Tys::new(arguments.to_vec()));
        Some(vec![Statement::IfCase {
            case: "poisoned".to_owned(),
            bindings: vec![Some("poisoned".to_owned())],
            value: error,
            then: self.drop_value(&poisoned, Expression::name("poisoned"), span)?,
        }])
    }

    /// What drops `table`, a `HashMap` of `arguments`, its key, value and state, or a `HashSet`,
    /// its element and state: the runtime's drop, handed the state's drop and then the parts'.
    pub(super) fn table_drop(
        &self,
        arguments: &[Type],
        table: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let Some((state, parts)) = arguments.split_last() else {
            self.error(
                span,
                "rydshift: the drop of a hash table without its state's type",
            );
            return None;
        };
        let mut handed = vec![self.dropping_closure(state, span)?];
        for part in parts {
            handed.push(self.dropping_closure(part, span)?);
        }
        Some(vec![Statement::Expression(
            table.member("drop").call(handed).tried(),
        )])
    }

    /// What drops `rc`, an `Rc` of a value of `held`.
    pub(super) fn rc_drop(
        &self,
        held: Option<&Type>,
        rc: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let dropped = match held {
            // An `Rc` of a slice owns each element of it.
            Some(slice @ Type::Slice(element)) if self.has_glue(element, span)? => {
                vec![Expression::Closure {
                    params: vec![("dropped".to_owned(), self.swift_type(slice, Some(span))?)],
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    body: self.drop_all(element, Expression::name("dropped"), span)?,
                }]
            }
            Some(held) if self.has_glue(held, span)? => vec![self.dropping_closure(held, span)?],
            Some(_) | None => Vec::new(),
        };
        Some(vec![Statement::Expression(
            rc.member("release").call(dropped).tried(),
        )])
    }
}
