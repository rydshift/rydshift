//! Constants and statics, static members of their module's namespace. Rust evaluates each as it
//! compiles, so making it the first time it is read has no effect a program can see. A constant
//! that is a new value at each use is a function that makes it; any other, and a static, is made
//! once, and a `static mut` is read and written where it is. An associated constant of a trait is
//! a function of each impl's witness, and of the protocol's extension where the trait gives it.

use rydshift_ir::item::{Constant, ConstantKind, ConstantRead};

use crate::SwiftCodegen;
use crate::body::{Dest, Lowering};
use crate::runtime::{Runtime, panic_type};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Statement, Type as SwiftType,
};

impl<'ir> SwiftCodegen<'ir> {
    pub(crate) fn constant(&self, constant: &'ir Constant) -> Option<Declaration> {
        let (name, ty, body) = self.constant_value(constant)?;
        Some(match constant.kind {
            ConstantKind::Const(ConstantRead::Fresh) => constant_function(name, ty, body),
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
        throws: Some(panic_type()),
        output: ty,
        requirements: Vec::new(),
        body: Some(body),
    })
}
