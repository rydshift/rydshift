//! The member of a type of the crate's, or of its adapter, that meets a requirement of a protocol
//! of Swift's: an entry into the program, through the runtime's `Boundary`, that calls the impl's
//! method, what the platform hands coming to Rust and what Rust gives going back.

use rydshift_ir::host::swift::conformance::{
    RequirementAccess, SwiftConformance, SwiftRequirement,
};
use rydshift_ir::host::swift::{Operand, SwiftHostType};
use rydshift_ir::host::{HostProtocol, HostType};
use rydshift_ir::item::{Function, Trait, TraitMethod};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::APPLE;
use super::content::{Making, made_by};
use super::conversion::Handing;
use super::direct::makes;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};

/// What meets a protocol's requirements: the witness of the impl whose methods are called, and the
/// value they are called on.
pub(super) struct Conformer {
    pub(super) witness: SwiftType,
    pub(super) value: Expression,
    /// Whether what conforms is the impl's box, which holds the value.
    pub(super) boxed: bool,
}

/// Whether the witnesses of `trait_item`, which stands for a protocol of Swift's, have its method
/// `method`: each requirement but one that gives what conforms to such a protocol itself, whose
/// type only what conforms says, and no operation an extension of the protocol adds.
pub(crate) fn witnesses_method(trait_item: &Trait, method: &TraitMethod) -> bool {
    match &trait_item.host {
        None => true,
        Some(HostProtocol::Swift(conformance)) => {
            conformance.requirements.iter().any(|requirement| {
                requirement.method == method.symbol && requirement.conforming.is_none()
            })
        }
    }
}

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
        param_types: &[&'ir Type],
        requirement: &'ir SwiftRequirement,
        conformer: &Conformer,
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
        if param_types.len() != requirement.operands.len() {
            self.module.error(
                span,
                "rydshift: an impl's method does not take the parameters its requirement does",
            );
            return None;
        }
        let mut platform_params = Vec::new();
        let mut handed = Vec::new();
        for (operand, param_type) in requirement.operands.iter().zip(param_types) {
            handed.push(match operand {
                Operand::Conformer => conformer.value.clone(),
                Operand::Token => self.token(param_type, span)?,
                Operand::Argument { label, conversion } => {
                    let name = self.fresh("handed");
                    platform_params.push(Param {
                        escaping: true,
                        label: label.clone(),
                        name: name.clone(),
                        ty: self.platform_type(conversion, param_type, span)?,
                        inout: false,
                    });
                    self.rust_value(conversion, Expression::Name(name), param_type, span)?
                }
                Operand::Receiver(_) => return self.no_receiver(span),
            });
        }
        let given = self.fresh("given");
        let mut body = vec![Statement::Let {
            name: given.clone(),
            ty: Some(self.ty(&function.output, span)?),
            value: Some(
                Expression::TypeName(conformer.witness.clone())
                    .member(&name)
                    .call(handed)
                    .tried(),
            ),
        }];
        // What a property gives is content of the protocol its declaration says it conforms to,
        // and what an initializer makes is what conforms for it.
        let (output, returned) = match requirement.conforming {
            Some(trait_id) => (
                self.module
                    .content_type(trait_id, &function.output, Some(span))?,
                self.content_value(trait_id, Expression::Name(given), &function.output, span)?,
            ),
            None if makes(requirement.access) && conformer.boxed => (
                SwiftType::Conforming,
                made_by(
                    conformer.witness.clone(),
                    Making::Moved,
                    Expression::Name(given),
                ),
            ),
            None => (
                self.platform_type(&requirement.output, &function.output, span)?,
                self.platform_value(
                    &requirement.output,
                    Expression::Name(given),
                    &function.output,
                    Handing::Entry,
                    span,
                )?,
            ),
        };
        body.push(Statement::Return(Some(returned)));
        let made = apple("Boundary")
            .member("entered")
            .call(vec![Expression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: output.clone(),
                body,
            }]);
        Some(match requirement.access {
            RequirementAccess::Method => Declaration::Function(SwiftFunction {
                name: requirement.name.clone(),
                is_static: false,
                generics: Vec::new(),
                params: platform_params,
                throws: None,
                output,
                requirements: Vec::new(),
                body: Some(vec![Statement::Return(Some(made))]),
            }),
            RequirementAccess::Property => Declaration::Computed {
                name: requirement.name.clone(),
                ty: output,
                get: vec![Statement::Return(Some(made))],
                set: None,
            },
            // An initializer makes the conformer of what the impl's function gives.
            RequirementAccess::Initializer => Declaration::Initializer {
                params: platform_params,
                body: vec![Statement::Assign {
                    target: Expression::SelfValue,
                    value: made,
                }],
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
                    | SwiftHostType::Opaque { .. }
                    | SwiftHostType::Pending { .. },
                )
                | HostType::Web(_) => return self.no_token(span),
            },
            _ => return self.no_token(span),
        };
        Some(apple(proof).call(Vec::new()))
    }

    pub(super) fn no_receiver<T>(&self, span: SpanId) -> Option<T> {
        self.module
            .error(span, "rydshift: a requirement is handed no receiver");
        None
    }

    fn no_token<T>(&self, span: SpanId) -> Option<T> {
        self.module.error(
            span,
            "rydshift: a requirement is handed the proof of the platform or of the main thread",
        );
        None
    }
}
