//! A trait object of a trait of the crate's crossing a call, where it names a closure the two
//! sides hold otherwise: the module's conformer of the trait's object protocol at the types the
//! side it reaches holds, made of a closure per requirement that calls the original object with
//! what the method takes crossed back and gives what it gives crossed
//! (`items/objects/declaration/crossed.rs`). The original is dropped where the conformer is.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::RequirementCaller;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::{CROSSING, Instantiation, Toward};
use crate::body::Lowering;
use crate::items::objects::{CrossedMember, CrossedObject, fixing};
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Cast, Expression as SwiftExpression, Statement, Type as SwiftType};

impl Lowering<'_, '_> {
    /// `value`, an object of `declared`, of a trait of the crate's, as the side `toward` holds it.
    pub(super) fn crossed_object(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::TraitObject(object) = declared else {
            return self.module.unsupported(Some(span), CROSSING);
        };
        let TraitId::User(symbol) = object.trait_id else {
            return self.module.unsupported(Some(span), CROSSING);
        };
        let crossing = self.module.crossed_object(symbol, span)?;
        let original = self.settle(value, out);
        let mut fixed = Vec::new();
        for associated in &crossing.shape.associated {
            let Some(member) = associated.fixed(object) else {
                self.module.error(
                    span,
                    "rydshift: a trait object crossing generic code that leaves a member of its trait open",
                );
                return None;
            };
            let (_, to) = self.sides(member, instantiation, toward, span)?;
            fixed.push(to);
        }
        let mut handed = Vec::new();
        for member in &crossing.members {
            let made = match member {
                CrossedMember::Method {
                    index, requirement, ..
                } => self.crossed_method(
                    &original,
                    (&crossing, *index, requirement),
                    object,
                    instantiation,
                    toward,
                    span,
                )?,
                CrossedMember::Drop { .. } => SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    body: vec![Statement::Expression(
                        original.clone().member("drop").call(Vec::new()).tried(),
                    )],
                },
                CrossedMember::Layout { .. } => SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: Runtime::RustLayout.ty(Vec::new()),
                    body: vec![Statement::Return(Some(
                        original.clone().member("rustLayout").call(Vec::new()),
                    ))],
                },
                CrossedMember::Format { requirement, .. } => {
                    let formatter = self.fresh("formatter");
                    SwiftExpression::Closure {
                        params: vec![(formatter.clone(), Runtime::Formatter.ty(Vec::new()))],
                        throws: Some(panics()),
                        output: Runtime::FmtResult.ty(Vec::new()),
                        body: vec![Statement::Return(Some(
                            original
                                .clone()
                                .member(requirement)
                                .call(vec![SwiftExpression::name(&formatter)])
                                .tried(),
                        ))],
                    }
                }
                CrossedMember::Any { .. } => SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: Runtime::DynAny.ty(Vec::new()),
                    body: vec![Statement::Return(Some(
                        original.clone().member("dynAny").call(Vec::new()),
                    ))],
                },
            };
            handed.push(Argument {
                label: Some(member.label().to_owned()),
                value: made,
            });
        }
        let (_, to) = self.sides(declared, instantiation, toward, span)?;
        let made = SwiftExpression::TypeName(SwiftType::Named {
            path: crossing.path.clone(),
            arguments: fixed,
        })
        .call_with(handed);
        Some(SwiftExpression::Cast {
            value: Box::new(made),
            ty: to,
            cast: Cast::Up,
        })
    }

    /// The closure the conformer calls for the method at `index` of `crossing`'s shape, which
    /// the protocol requires as `requirement`: what it takes crossed back to `original`'s side,
    /// `original`'s method called with it, and what that gives crossed toward `toward`.
    fn crossed_method(
        &mut self,
        original: &SwiftExpression,
        (crossing, index, requirement): (&CrossedObject<'_>, usize, &str),
        object: &TraitObject,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let shape = &crossing.shape;
        let Some(method) = shape.methods.get(index) else {
            self.module.error(
                span,
                "rydshift: a crossed trait object's method its trait does not declare",
            );
            return None;
        };
        let method = method.method;
        let mut params = Vec::new();
        let mut body = Vec::new();
        let mut handed = Vec::new();
        for taken in method.params.iter().skip(1) {
            let declared = fixing(taken, shape.symbol, &shape.associated, object);
            let (_, to) = self.sides(&declared, instantiation, toward, span)?;
            let name = self.fresh("argument");
            params.push((name.clone(), to));
            handed.push(self.crossed(
                SwiftExpression::name(&name),
                &declared,
                instantiation,
                toward.back(),
                span,
                &mut body,
            )?);
        }
        if method.caller == RequirementCaller::Tracked {
            let name = self.fresh("caller");
            params.push((name.clone(), Runtime::Location.ty(Vec::new())));
            handed.push(SwiftExpression::name(&name));
        }
        let output = fixing(&method.output, shape.symbol, &shape.associated, object);
        let (_, given) = self.sides(&output, instantiation, toward, span)?;
        let called = original.clone().member(requirement).call(handed).tried();
        let crossed = self.crossed(called, &output, instantiation, toward, span, &mut body)?;
        body.push(Statement::Return(Some(crossed)));
        Some(SwiftExpression::Closure {
            params,
            throws: Some(panics()),
            output: given,
            body,
        })
    }
}
