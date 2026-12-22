//! Constants and statics, static members of their module's namespace. Rust evaluates each as it
//! compiles, so making it the first time it is read has no effect a program can see. A constant
//! that is a new value at each use is a function that makes it; any other, and a static, is made
//! once, and a `static mut` is read and written where it is. A `thread_local!` is the runtime's
//! `LocalKey`, which makes each thread's value with its initializer the first time the thread
//! reads it, and drops it with its glue as the thread exits. An associated constant of a trait
//! is a function of each impl's witness, and of the protocol's extension where the trait gives
//! it. What is made once is made on whichever thread first reads it, so only a constant made at
//! each read may be made by code of the main actor's, and is the main actor's then.

use rydshift_ir::item::{Constant, ConstantKind, ConstantRead, ThreadLocalInit};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::{Ty, Type};

use crate::SwiftCodegen;
use crate::body::references::mut_ref;
use crate::body::{Dest, Lowering};
use crate::runtime::thrown::panics;
use crate::runtime::{Concurrency, Runtime};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Literal, Statement,
    Type as SwiftType,
};

impl<'ir> SwiftCodegen<'ir> {
    pub(crate) fn constant(&self, constant: &'ir Constant) -> Option<Declaration> {
        let read = match constant.kind {
            ConstantKind::ThreadLocal(init) => return self.thread_local(constant, init),
            ConstantKind::Const(read) => Some(read),
            ConstantKind::Static { .. } => None,
        };
        let main_actor = self.context.main_actor.runs_on_main(constant.symbol);
        let outer_main_actor = self.on_main_actor.replace(main_actor);
        let value = self.constant_value(constant);
        self.on_main_actor.set(outer_main_actor);
        let (name, ty, body) = value?;
        Some(match read {
            Some(ConstantRead::Fresh) => {
                self.isolated(constant.symbol, constant_function(name, ty, body))
            }
            Some(ConstantRead::Shared | ConstantRead::Copied) | None => self.isolated_made(
                constant.symbol,
                Declaration::Static {
                    name,
                    value: Runtime::Panics.value().member("evaluated").call(vec![
                        Expression::Closure {
                            params: Vec::new(),
                            throws: Some(panics()),
                            output: ty.clone(),
                            body,
                        },
                    ]),
                    ty,
                },
            ),
        })
    }

    /// The place of `constant`, a static whose address the crate reads, a static of the module
    /// beside it: the static's `MutRef`, in storage of its size reserved once, as Rust's static
    /// lies in one place for as long as the program runs.
    pub(crate) fn static_place(&self, constant: &Constant) -> Option<Declaration> {
        let ConstantKind::Static {
            mutable: false,
            size,
        } = constant.kind
        else {
            return None;
        };
        let reference = Type::Reference {
            mutable: false,
            pointee: Ty::new(constant.ty.clone()),
        };
        if !self.held_reference(&reference) {
            return None;
        }
        let span = self.symbol_span(constant.symbol);
        let path = self
            .context
            .index
            .path(self.context.krate, constant.symbol)?;
        let ty = self.swift_type(&constant.ty, span)?;
        let storage =
            Runtime::RawPointers
                .value()
                .member("storage")
                .call(vec![Expression::Literal(Literal::Integer {
                    magnitude: u128::from(size),
                    negative: false,
                })]);
        let place = mut_ref(
            Expression::qualified(&path)?,
            ty.clone(),
            "written".to_owned(),
        )
        .member("placed")
        .call_labelled("at", storage);
        Some(self.isolated_made(
            constant.symbol,
            Declaration::Static {
                name: static_place_name(constant.symbol),
                ty: Runtime::MutRef.ty(vec![ty]),
                value: place,
            },
        ))
    }

    /// A `thread_local!`: the runtime's `LocalKey`, a static of the module, of the initializer of
    /// each thread's value, and of its glue where it has any, which the runtime runs as the
    /// thread exits, the main thread's as the process ends.
    fn thread_local(&self, constant: &'ir Constant, init: ThreadLocalInit) -> Option<Declaration> {
        let span = self.symbol_span(constant.symbol);
        let Type::Std(StdType::LocalKey, arguments) = &constant.ty else {
            self.error_at(
                span,
                "rydshift: a `thread_local!` whose type is no `LocalKey`",
            );
            return None;
        };
        let Some(held) = arguments.first() else {
            self.error_at(
                span,
                "rydshift: a `thread_local!` without the type of its value",
            );
            return None;
        };
        let output = self.swift_type(held, span)?;
        let (name, ty, body) = self.constant_value(constant)?;
        // A key whose value has glue says when a thread gets its value, which a `set` then
        // replaces and drops or stands in for.
        let glued = self.has_glue(held, constant.body.value.span)?;
        let initializer = Expression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output,
            body,
        };
        let mut handed = vec![match (glued, init) {
            (true, ThreadLocalInit::Const) => Argument {
                label: Some("constant".to_owned()),
                value: initializer,
            },
            (true, ThreadLocalInit::Lazy)
            | (false, ThreadLocalInit::Lazy | ThreadLocalInit::Const) => {
                Argument::unlabelled(initializer)
            }
        }];
        if glued {
            handed.push(Argument {
                label: Some("drop".to_owned()),
                value: self.dropping_closure(held, constant.body.value.span)?,
            });
        }
        Some(Declaration::Static {
            name,
            value: Runtime::Concurrency(Concurrency::LocalKey)
                .value()
                .call_with(handed),
            ty,
        })
    }

    /// An associated constant of a trait's impl, or the default its trait gives it: a function
    /// that makes it, as a generic witness holds no static and each impl's value is its own.
    pub(crate) fn associated_constant(&self, constant: &'ir Constant) -> Option<Declaration> {
        let (name, ty, body) = self.constant_value(constant)?;
        Some(constant_function(name, ty, body))
    }

    /// The name of `constant`, its Swift type and what returns its value.
    fn constant_value(
        &self,
        constant: &'ir Constant,
    ) -> Option<(String, SwiftType, Vec<Statement>)> {
        let span = self.symbol_span(constant.symbol);
        let Some(name) = self.symbol_name(constant.symbol) else {
            self.error_unplaced("rydshift: a constant the symbol table does not name");
            return None;
        };
        let ty = self.swift_type(&constant.ty, span)?;
        let mut lowering = Lowering::new(self, &constant.body, constant.symbol);
        // A constant of an addressed reference is its `MutRef`, as its type writes it.
        lowering.returns_addressed = self.held_reference(&constant.ty);
        let mut body = Vec::new();
        // What follows the value never runs: it returns.
        let _ = lowering.lower_into(&constant.body.value, &Dest::Return, &mut body);
        Some((name, ty, body))
    }
}

/// A static function `name` that returns `body`'s value, of `ty`.
fn constant_function(name: String, ty: SwiftType, body: Vec<Statement>) -> Declaration {
    Declaration::Function(SwiftFunction {
        name,
        is_static: true,
        generics: Vec::new(),
        params: Vec::new(),
        throws: Some(panics()),
        output: ty,
        requirements: Vec::new(),
        body: Some(body),
    })
}

/// The name of the place of the static `symbol` (`static_place`), which no Rust item of the
/// module is named.
pub(crate) fn static_place_name(symbol: SymbolId) -> String {
    format!("staticPlace{}_{}", symbol.krate.0, symbol.index)
}
