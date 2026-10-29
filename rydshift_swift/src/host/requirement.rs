//! The member of a type of the crate's, or of its adapter, that meets a requirement of a protocol
//! of Swift's: an entry into the program, through the runtime's `Boundary`, that calls the impl's
//! method, what the platform hands coming to Rust and what Rust gives going back.

use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::conformance::{
    RequirementAccess, SwiftConformance, SwiftRequirement,
};
use rydshift_ir::host::swift::{Operand, SwiftHostType};
use rydshift_ir::item::{Function, Param as IrParam};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::APPLE;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::panic_type;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};

/// `RydshiftApple.name` as a value.
pub(super) fn apple(name: &str) -> Expression {
    Expression::TypeName(SwiftType::named(APPLE, &[name]))
}

impl<'ir> SwiftCodegen<'ir> {
    /// The requirement `function`, a method of an impl, is: the trait's method of its name.
    pub(super) fn requirement_of(
        &self,
        function: &Function,
        conformance: &'ir SwiftConformance,
    ) -> Option<&'ir SwiftRequirement> {
        let symbols = &self.context.krate.symbols;
        let name = &symbols.get(function.symbol)?.name;
        conformance.requirements.iter().find(|requirement| {
            symbols
                .get(requirement.method)
                .is_some_and(|method| method.name == *name)
        })
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The member that meets `requirement`, which `function`, the impl's, is, on `conformer`,
    /// the value of the impl's type: what the platform hands comes to Rust, the impl's method
    /// runs, and what it gives goes back.
    pub(super) fn requirement_member(
        &mut self,
        function: &'ir Function,
        params: &'ir [IrParam],
        requirement: &'ir SwiftRequirement,
        witness: &SwiftType,
        conformer: Expression,
        span: SpanId,
    ) -> Option<Declaration> {
        let Some(name) = self
            .module
            .context
            .krate
            .symbols
            .get(function.symbol)
            .map(|symbol| symbol.name.clone())
        else {
            self.module
                .error(span, "rydshift: a function the symbol table does not name");
            return None;
        };
        if params.len() != requirement.operands.len() {
            self.module.error(
                span,
                "rydshift: an impl's method does not take the parameters its requirement does",
            );
            return None;
        }
        let mut platform_params = Vec::new();
        let mut handed = Vec::new();
        for (operand, param) in requirement.operands.iter().zip(params) {
            handed.push(match operand {
                Operand::Conformer => conformer.clone(),
                Operand::Token => self.token(&param.ty, span)?,
                Operand::Argument { label, conversion } => {
                    let name = self.fresh("handed");
                    platform_params.push(Param {
                        label: label.clone(),
                        name: name.clone(),
                        ty: self.platform_type(conversion, &param.ty, span)?,
                        inout: false,
                    });
                    self.rust_value(conversion, Expression::Name(name), &param.ty, span)?
                }
                Operand::Receiver(_) => {
                    self.module
                        .error(span, "rydshift: a requirement is handed no receiver");
                    return None;
                }
            });
        }
        let output = self.platform_type(&requirement.output, &function.output, span)?;
        let given = self.fresh("given");
        let body = vec![
            Statement::Let {
                name: given.clone(),
                ty: Some(self.ty(&function.output, span)?),
                value: Some(
                    Expression::TypeName(witness.clone())
                        .member(&name)
                        .call(handed)
                        .tried(),
                ),
            },
            Statement::Return(Some(self.platform_value(
                &requirement.output,
                Expression::Name(given),
                &function.output,
                span,
            )?)),
        ];
        let entered = vec![Statement::Return(Some(
            apple("Boundary")
                .member("entered")
                .call(vec![Expression::Closure {
                    params: Vec::new(),
                    throws: Some(panic_type()),
                    output: output.clone(),
                    body,
                }]),
        ))];
        Some(match requirement.access {
            RequirementAccess::Method => Declaration::Function(SwiftFunction {
                name: requirement.name.clone(),
                is_static: false,
                generics: Vec::new(),
                params: platform_params,
                throws: None,
                output,
                requirements: Vec::new(),
                body: Some(entered),
            }),
            RequirementAccess::Property => Declaration::Computed {
                name: requirement.name.clone(),
                ty: output,
                get: entered,
                set: None,
            },
        })
    }

    /// The proof of `ty` the platform hands a requirement: that the program runs on one of
    /// Apple's platforms, or on the main thread, where an adapter's methods run.
    fn token(&self, ty: &Type, span: SpanId) -> Option<Expression> {
        let proof = match ty {
            Type::Host(host) => match host.as_ref() {
                HostType::Swift(SwiftHostType::MainThread) => "MainThread",
                HostType::Swift(SwiftHostType::Platform) => "Platform",
                HostType::Swift(
                    SwiftHostType::Class { .. }
                    | SwiftHostType::Existential { .. }
                    | SwiftHostType::Structure { .. }
                    | SwiftHostType::Error
                    | SwiftHostType::Available(_)
                    | SwiftHostType::Opaque { .. },
                )
                | HostType::Web(_) => return self.no_token(span),
            },
            _ => return self.no_token(span),
        };
        Some(apple(proof).call(Vec::new()))
    }

    fn no_token<T>(&self, span: SpanId) -> Option<T> {
        self.module.error(
            span,
            "rydshift: a requirement is handed the proof of the platform or of the main thread",
        );
        None
    }
}
