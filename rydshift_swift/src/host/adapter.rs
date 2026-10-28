//! A protocol of Swift's that a trait stands for, and the adapters that make values of the crate's
//! conform to it. The trait's protocol has only what makes an adapter of a value; each impl's
//! witness has its adapter, a final class of Objective-C's that holds the value and has a method
//! for each requirement the impl writes and none other, since the platform asks an object which it
//! responds to. Each method is an entry into the program, through the runtime's `Boundary`, and
//! calls the impl's. The value is dropped when the platform and Rust let go of the adapter, on the
//! main thread.

use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::adapter::{SwiftAdapter, SwiftRequirement};
use rydshift_ir::host::swift::{Operand, SwiftHostType, SwiftPath};
use rydshift_ir::item::{Code, Function, Impl, Param as IrParam};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::APPLE;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::decisions;
use crate::runtime::panic_type;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};

/// The static requirement of a trait's protocol that makes an adapter of a value.
pub(crate) const ADAPT: &str = "_adapt";

/// The class of an impl's adapter, in its witness.
const ADAPTER: &str = "Adapter";

/// The value an adapter holds.
const VALUE: &str = "value";

/// `RydshiftApple.name` as a value.
fn apple(name: &str) -> Expression {
    Expression::TypeName(SwiftType::named(APPLE, &[name]))
}

/// `_ value: ty`.
fn value_param(ty: SwiftType) -> Param {
    Param {
        label: None,
        name: VALUE.to_owned(),
        ty,
        inout: false,
    }
}

/// `self.value`.
fn held() -> Expression {
    Expression::SelfValue.member(VALUE)
}

impl<'ir> SwiftCodegen<'ir> {
    /// The protocol of the trait `name`, which stands for `adapter`'s: the value's type, and what
    /// makes an adapter of one.
    pub(crate) fn adapter_protocol(
        &self,
        name: String,
        adapter: &SwiftAdapter,
        span: SpanId,
    ) -> Option<Declaration> {
        Some(Declaration::Protocol {
            name,
            members: vec![
                Declaration::AssociatedType {
                    name: "Value".to_owned(),
                },
                Declaration::Function(SwiftFunction {
                    name: ADAPT.to_owned(),
                    is_static: true,
                    generics: Vec::new(),
                    params: vec![value_param(SwiftType::named("Value", &[]))],
                    throws: None,
                    output: self.existential(&adapter.protocol, span)?,
                    requirements: Vec::new(),
                    body: None,
                }),
            ],
        })
    }

    /// `any` of the protocol at `path`.
    fn existential(&self, path: &SwiftPath, span: SpanId) -> Option<SwiftType> {
        self.uses_platform();
        Some(SwiftType::Existential(Box::new(
            self.framework_type(path, Some(span))?,
        )))
    }

    /// What the witness of `implementation`, an impl of a trait that stands for `adapter`'s
    /// protocol, has of its own: its adapter's class, and what makes one of a value.
    pub(crate) fn adapter_members(
        &self,
        implementation: &'ir Impl,
        adapter: &'ir SwiftAdapter,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        if self.context.program.isolation == decisions::Isolation::Nonisolated {
            self.error(
                place,
                "rydshift: an adapter runs on the main actor: set `isolation = \"main-actor\"` in `[translation]`",
            );
            return None;
        }
        let value = self.swift_type(&implementation.self_ty, Some(place))?;
        let protocol = self.framework_type(&adapter.protocol, Some(place))?;
        let object = self.framework_type(
            &SwiftPath {
                module: "ObjectiveC".to_owned(),
                names: vec!["NSObject".to_owned()],
            },
            Some(place),
        )?;
        let witness = self.impl_witness(implementation, &[], &[], place)?;
        let mut members = vec![
            Declaration::Stored {
                name: VALUE.to_owned(),
                ty: value.clone(),
            },
            Declaration::Initializer {
                params: vec![value_param(value)],
                body: vec![
                    Statement::Assign {
                        target: held(),
                        value: Expression::name(VALUE),
                    },
                    Statement::Expression(Expression::SuperInit),
                ],
            },
        ];
        // The value is dropped on the main thread, where the adapter is isolated to.
        let drops = self.drop_value(&implementation.self_ty, held(), place)?;
        if !drops.is_empty() {
            members.push(Declaration::Deinit(vec![Statement::Expression(
                apple("Boundary")
                    .member("entered")
                    .call(vec![Expression::Closure {
                        params: Vec::new(),
                        throws: Some(panic_type()),
                        output: SwiftType::unit(),
                        body: drops,
                    }]),
            )]));
        }
        for function in &implementation.functions {
            let Some(requirement) = self.requirement_of(function, adapter) else {
                self.error(
                    place,
                    "rydshift: a method of an adapter's impl that is no requirement of its protocol",
                );
                return None;
            };
            let Code::Body { params, body } = &function.code else {
                return self.unsupported(Some(place), "an island function");
            };
            let mut lowering = Lowering::new(self, body, function.symbol);
            members.push(lowering.adapted(function, params, requirement, &witness, place)?);
        }
        Some(vec![
            Declaration::Class {
                name: ADAPTER.to_owned(),
                superclass: object,
                conforms: vec![protocol],
                members,
            },
            Declaration::Function(SwiftFunction {
                name: ADAPT.to_owned(),
                is_static: true,
                generics: Vec::new(),
                params: vec![value_param(SwiftType::named("Value", &[]))],
                throws: None,
                output: self.existential(&adapter.protocol, place)?,
                requirements: Vec::new(),
                body: Some(vec![Statement::Return(Some(
                    Expression::name(ADAPTER).call(vec![Expression::name(VALUE)]),
                ))]),
            }),
        ])
    }

    /// The requirement `function`, a method of an impl, is: the trait's method of its name.
    fn requirement_of(
        &self,
        function: &Function,
        adapter: &'ir SwiftAdapter,
    ) -> Option<&'ir SwiftRequirement> {
        let symbols = &self.context.krate.symbols;
        let name = &symbols.get(function.symbol)?.name;
        adapter.requirements.iter().find(|requirement| {
            symbols
                .get(requirement.method)
                .is_some_and(|method| method.name == *name)
        })
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The adapter's method for `requirement`, which `function`, the impl's, is: what the
    /// platform hands comes to Rust, the impl's method runs, and what it gives goes back.
    fn adapted(
        &mut self,
        function: &'ir Function,
        params: &'ir [IrParam],
        requirement: &'ir SwiftRequirement,
        witness: &SwiftType,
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
                Operand::Conformer => held(),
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
        Some(Declaration::Function(SwiftFunction {
            name: requirement.name.clone(),
            is_static: false,
            generics: Vec::new(),
            params: platform_params,
            throws: None,
            output: output.clone(),
            requirements: Vec::new(),
            body: Some(vec![Statement::Return(Some(
                apple("Boundary")
                    .member("entered")
                    .call(vec![Expression::Closure {
                        params: Vec::new(),
                        throws: Some(panic_type()),
                        output,
                        body,
                    }]),
            ))]),
        }))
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
                    | SwiftHostType::Available(_),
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
