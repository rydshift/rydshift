//! A call through a bound of a provided method of an iterator trait the runtime's holders do not
//! carry (`provided.rs`): the receiver's impl's own of the method where its witness says it
//! writes one, which Rust calls wherever the call is made; else its own of a method the default
//! reaches, as the default reaches it; else the standard library's. Each is lowered in its own
//! branch, so what the call evaluates is evaluated once.

mod fallbacks;

use rydshift_ir::call::{Call, ProofSource, ProvidedCall, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::Generics;
use rydshift_ir::provided::ProvidedMethod;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use self::fallbacks::{Answer, Comparison, Mapped, Through, fallbacks};
use super::functions::trait_methods::WitnessCall;
use crate::body::Lowering;
use crate::items::names::method_name;
use crate::provided::CARRIED;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// Whether a call of `provided` reaches an impl's own of it by its witness's requirement: one the
/// runtime does not carry, through a bound, whose impl only the caller knows.
pub(super) fn reaches_own(provided: &ProvidedCall) -> bool {
    !CARRIED.contains(&provided.method)
        && matches!(
            provided.receiver.source,
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
        )
}

/// A call through a bound of a provided method, as each branch of it lowers it.
#[derive(Clone)]
struct Site<'ir> {
    provided: &'ir ProvidedCall,
    arguments: &'ir [Expression],
    /// The witness of the receiver's impl.
    witness: SwiftType,
    span: SpanId,
}

/// The name of the requirement `method` is.
fn requirement_name(method: ProvidedMethod) -> String {
    method_name(method.rust_name(), TraitId::Std(method.trait_id()))
}

/// Whether the impl `witness` names writes its own of `method`.
fn owns(witness: &SwiftType, method: ProvidedMethod) -> SwiftExpression {
    SwiftExpression::TypeName(witness.clone())
        .member("owns")
        .call(vec![SwiftExpression::Implicit(requirement_name(method))])
}

/// The helper of the runtime's that makes the comparison `comparison` and hands it on
/// (`ProvidedDefaults.swift`).
const fn comparing(comparison: Comparison) -> &'static str {
    match comparison {
        Comparison::Eq => "eqByEq",
        Comparison::PartialCmp => "partialCmpByPartialCmp",
        Comparison::Cmp => "cmpByCmp",
        Comparison::LessOrEqual => "isSortedByLe",
    }
}

/// What `method`, a method a default reaches, gives where the call gives `output`.
fn linked_output(method: ProvidedMethod, output: &Type) -> Type {
    if matches!(
        method,
        ProvidedMethod::PartialCmp | ProvidedMethod::PartialCmpBy
    ) {
        Type::Std(
            StdType::Option,
            vec![Type::Std(StdType::Ordering, Vec::new())],
        )
    } else {
        output.clone()
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `call`, a call through a bound of `provided`, which `expression` is.
    pub(super) fn provided_call(
        &mut self,
        provided: &'ir ProvidedCall,
        call: &'ir Call,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        let site = Site {
            provided,
            arguments,
            witness: self.module.witness_type(&provided.receiver, span)?,
            span,
        };
        let ty = self.module.swift_type(&expression.ty, Some(span))?;
        let result = self.fresh("provided");
        let assigned = |value: SwiftExpression| Statement::Assign {
            target: SwiftExpression::name(&result),
            value,
        };
        // The standard library's, where the impl writes none of them.
        let mut otherwise = Vec::new();
        let standard = self.dispatched_item(call, arguments, expression, &mut otherwise)?;
        otherwise.push(assigned(standard));
        let reaching = fallbacks(provided.method);
        for (position, reached) in reaching.iter().enumerate().rev() {
            // The default that calls it, in the standard library, is where it reports.
            let calling = match position
                .checked_sub(1)
                .and_then(|before| reaching.get(before))
            {
                Some(before) => before.method,
                None => provided.method,
            };
            let Some(at) = calling.reached_at(reached.method) else {
                self.module.error(
                    span,
                    "rydshift: a provided method reached where the standard library calls it nowhere",
                );
                return None;
            };
            let at = CallerLocation::Std(StdPanicSite::Iterators(at));
            let Some(link) = provided
                .links
                .iter()
                .find(|link| link.method == reached.method)
            else {
                continue;
            };
            let mut then = Vec::new();
            let (name, extra) = match reached.through {
                Through::Same => (requirement_name(reached.method), Vec::new()),
                // `cmp` pins what it compares to its items, whose glue `cmp_by` takes.
                Through::Comparing(Comparison::Cmp) => (
                    comparing(Comparison::Cmp).to_owned(),
                    vec![self.item_glue(&site)?],
                ),
                Through::Comparing(comparison) => (comparing(comparison).to_owned(), Vec::new()),
                Through::Mapping(Mapped::Keyed) => (
                    "mapKeyed".to_owned(),
                    self.keyed_glue(&site, &link.declared)?,
                ),
                Through::Mapping(Mapped::Itself) => ("mapItself".to_owned(), Vec::new()),
            };
            let output = linked_output(reached.method, &expression.ty);
            let called = self.own_call(&site, name, extra, Some(at), &output, &mut then)?;
            match self.answered(called, reached.answer, &mut then) {
                Some(value) => then.push(assigned(value)),
                None => then.push(Statement::Expression(
                    SwiftExpression::path("Swift", &["fatalError"]).call(vec![
                        SwiftExpression::Literal(Literal::String(
                            "an impl's own map gave back a Map".to_owned(),
                        )),
                    ]),
                )),
            }
            otherwise = vec![Statement::If {
                condition: owns(&site.witness, reached.method),
                then,
                otherwise: Some(otherwise),
            }];
        }
        let mut own = Vec::new();
        let called = self.own_call(
            &site,
            requirement_name(provided.method),
            Vec::new(),
            call.caller.or(call.site),
            &expression.ty,
            &mut own,
        )?;
        own.push(assigned(called));
        out.push(Statement::Let {
            name: result.clone(),
            ty: Some(ty),
            value: None,
        });
        out.push(Statement::If {
            condition: owns(&site.witness, provided.method),
            then: own,
            otherwise: Some(otherwise),
        });
        Some(SwiftExpression::name(&result))
    }

    /// The call of `name` on the witness, a requirement or a default's helper in the shape of the
    /// requirement of the call's own method, handed what the trait declares that method to take
    /// and `extra`, and the location `caller`, which gives `output`.
    fn own_call(
        &mut self,
        site: &Site<'ir>,
        name: String,
        extra: Vec<SwiftExpression>,
        caller: Option<CallerLocation>,
        output: &Type,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let provided = site.provided;
        let handed = &provided.arguments;
        let call = WitnessCall {
            name,
            witness: site.witness.clone(),
            generics: &provided.declared,
            params: &provided.params,
            lending: &[],
            output,
            trait_item: None,
            proofs: &handed.proofs,
            // The declaration's parameters are the method's own, after the trait's `Self`.
            type_arguments: handed.type_arguments.get(1..).unwrap_or_default(),
            dropped: handed.type_arguments.get(1..).unwrap_or_default(),
            layouts: None,
            required: Vec::new(),
            const_arguments: &handed.const_arguments,
            extra,
            caller,
        };
        self.witness_method_call(&call, site.arguments, output, site.span, out)
    }

    /// The glue type of the receiver's items.
    fn item_glue(&self, site: &Site<'ir>) -> Option<SwiftExpression> {
        let item = Type::Projection {
            trait_ref: Box::new(site.provided.receiver.trait_ref.clone()),
            associated: AssociatedTypeId::Std(StdAssociatedType::Item),
        };
        Some(SwiftExpression::Metatype(
            self.module.drop_glue_type(&item, site.span)?,
        ))
    }

    /// The glue of what `max_by_key` and `min_by_key` map each item to, `(key, item)`, as `map`,
    /// declared as `map`, takes it.
    fn keyed_glue(&self, site: &Site<'ir>, map: &Generics) -> Option<Vec<SwiftExpression>> {
        let handed = &site.provided.arguments;
        let item = Type::Projection {
            trait_ref: Box::new(site.provided.receiver.trait_ref.clone()),
            associated: AssociatedTypeId::Std(StdAssociatedType::Item),
        };
        let key = handed.type_arguments.get(1).cloned().unwrap_or(Type::Unit);
        // The closure `map` takes is its own, and is handed no glue; `map` bounds nothing that
        // gives a type.
        self.module.standard_drop_glues(
            map,
            &[Type::Tuple(vec![key, item]), Type::Unit],
            &[],
            site.span,
        )
    }

    /// What the default makes of `called`, where it returns: nothing where it does not, once the
    /// call is made.
    fn answered(
        &mut self,
        called: SwiftExpression,
        answer: Answer,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match answer {
            Answer::Itself => Some(called),
            Answer::Not => Some(SwiftExpression::Prefix {
                operator: "!",
                operand: Box::new(called),
            }),
            Answer::Never => {
                out.push(Statement::Assign {
                    target: SwiftExpression::name("_"),
                    value: called,
                });
                None
            }
            Answer::OneOf(orderings) => {
                let ordering = self.fresh("ordering");
                out.push(Statement::Let {
                    name: ordering.clone(),
                    ty: None,
                    value: Some(called),
                });
                orderings
                    .iter()
                    .map(|name| SwiftExpression::Binary {
                        operator: "==",
                        lhs: Box::new(SwiftExpression::name(&ordering)),
                        rhs: Box::new(SwiftExpression::Implicit((*name).to_owned())),
                    })
                    .reduce(|either, or| SwiftExpression::Binary {
                        operator: "||",
                        lhs: Box::new(either),
                        rhs: Box::new(or),
                    })
            }
        }
    }
}
