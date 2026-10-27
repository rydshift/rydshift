//! Constants and statics, static members of their module's namespace. Rust evaluates each as it
//! compiles, so making it the first time it is read has no effect a program can see. A constant
//! that is a new value at each use is a function that makes it; any other, and a static, is made
//! once, and a `static mut` is read and written where it is.

use rydshift_ir::item::{Constant, ConstantKind, ConstantRead};

use crate::SwiftCodegen;
use crate::body::{Dest, Lowering};
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Declaration, Expression, Function as SwiftFunction};

impl<'ir> SwiftCodegen<'ir> {
    pub(crate) fn constant(&self, constant: &'ir Constant) -> Option<Declaration> {
        let span = self.symbol_span(constant.symbol);
        let Some(name) = self
            .context
            .krate
            .symbols
            .get(constant.symbol)
            .map(|symbol| symbol.name.clone())
        else {
            self.error_unplaced("rydshift: a constant the symbol table does not name");
            return None;
        };
        let ty = self.swift_type(&constant.ty, span)?;
        let mut lowering = Lowering::new(self, &constant.body, constant.symbol);
        let mut body = Vec::new();
        // What follows the value never runs: it returns.
        let _ = lowering.lower_into(&constant.body.value, &Dest::Return, &mut body);
        Some(match constant.kind {
            ConstantKind::Const(ConstantRead::Fresh) => Declaration::Function(SwiftFunction {
                name,
                is_static: true,
                generics: Vec::new(),
                params: Vec::new(),
                throws: Some(panic_type()),
                output: ty,
                requirements: Vec::new(),
                body: Some(body),
            }),
            ConstantKind::Const(ConstantRead::Shared | ConstantRead::Copied)
            | ConstantKind::Static { .. } => Declaration::Static {
                name,
                value: Runtime::Panics.value().member("evaluated").call(vec![
                    Expression::Closure {
                        params: Vec::new(),
                        throws: Some(panic_type()),
                        output: ty.clone(),
                        body,
                    },
                ]),
                ty,
            },
        })
    }
}
