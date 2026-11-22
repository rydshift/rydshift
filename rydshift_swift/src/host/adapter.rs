//! A protocol of Swift's that a trait stands for, and the adapters that make values of the crate's
//! conform to it. The trait's protocol has only what makes an adapter of a value; each impl's
//! witness has its adapter, a final class of Objective-C's that holds the value and has a method
//! for each requirement the impl writes and none other, since the platform asks an object which it
//! responds to. Each method is an entry into the program, through the runtime's `Boundary`, and
//! calls the impl's. The value is dropped when the platform and Rust let go of the adapter, on the
//! main thread.

use rydshift_ir::body::Body;
use rydshift_ir::host::swift::SwiftPath;
use rydshift_ir::host::swift::conformance::SwiftConformance;
use rydshift_ir::item::{Code, Impl};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::requirement::{Conformer, apple};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::generics::type_params;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};

/// The static requirement of a trait's protocol that makes an adapter of a value.
pub(crate) const ADAPT: &str = "_adapt";

/// The class of an impl's adapter, in its witness.
const ADAPTER: &str = "Adapter";

/// The value an adapter holds.
const VALUE: &str = "value";

/// `_ value: ty`.
fn value_param(ty: SwiftType) -> Param {
    Param {
        escaping: true,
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
    /// The protocol of the trait `name`, which stands for `adapter`'s: its associated members and
    /// what makes an adapter of its value.
    pub(crate) fn adapter_protocol(
        &self,
        name: String,
        adapter: &SwiftConformance,
        span: SpanId,
        mut members: Vec<Declaration>,
    ) -> Option<Declaration> {
        members.push(Declaration::Function(SwiftFunction {
            name: ADAPT.to_owned(),
            is_static: true,
            generics: Vec::new(),
            params: vec![value_param(SwiftType::named("Value", &[]))],
            throws: None,
            output: self.existential(&adapter.protocol, span)?,
            requirements: Vec::new(),
            body: None,
        }));
        Some(Declaration::Protocol {
            name,
            primary_associated: Vec::new(),
            conforms: Vec::new(),
            requirements: Vec::new(),
            members,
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
        adapter: &'ir SwiftConformance,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let value = self.swift_type(&implementation.self_ty, Some(place))?;
        let protocol = self.framework_type(&adapter.protocol, Some(place))?;
        let object = self.framework_type(
            &SwiftPath {
                module: "ObjectiveC".to_owned(),
                names: vec!["NSObject".to_owned()],
            },
            Some(place),
        )?;
        let type_arguments: Vec<_> = type_params(&implementation.generics)
            .map(|param| rydshift_ir::types::Type::Parameter(param.id.clone()))
            .collect();
        let conformer = Conformer {
            witness: self.impl_witness(implementation, &type_arguments, &[], place)?,
            value: held(),
            builder: None,
        };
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
                        throws: Some(panics()),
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
            // An island's method has no body here: its member calls the witness's binding.
            let empty;
            let (body, param_types): (&Body, Vec<&Type>) = match &function.code {
                Code::Body { params, body } => {
                    (body, params.iter().map(|param| &param.ty).collect())
                }
                Code::Island(island) => {
                    empty = Body::empty(place);
                    (
                        &empty,
                        island.params.iter().map(|param| &param.ty).collect(),
                    )
                }
            };
            let mut lowering = Lowering::new(self, body, function.symbol);
            members.push(lowering.requirement_member(
                function,
                &param_types,
                requirement,
                &conformer,
                place,
            )?);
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
}
