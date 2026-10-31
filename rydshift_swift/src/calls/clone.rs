//! `Clone::clone` and `Default::default`, by the impl their proof selects.

use rydshift_ir::call::{Call, Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::clone::CloneFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::expressions::tuple_field;
use crate::runtime::panic_type;
use crate::swift::{Catch, Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn clone_call(
        &mut self,
        function: CloneFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(proof) = call.proofs.first() else {
            self.module.error(
                span,
                "rydshift: a call of `Clone` or `Default` without its impl",
            );
            return None;
        };
        let method = match function {
            CloneFunction::Clone => "clone",
            CloneFunction::Default => "default",
            CloneFunction::CloneFrom => {
                return self.module.unsupported(Some(span), "`clone_from`");
            }
        };
        if function == CloneFunction::Default {
            let witness = self.witness(proof, span)?;
            return Some(witness.member(method).call(Vec::new()).tried());
        }
        // A vector of elements with glue drops the clones made before one that panics, with glue
        // no witness can be handed.
        if let (ProofSource::Standard, Type::Std(StdType::Vec, elements)) =
            (&proof.source, &proof.trait_ref.self_ty)
            && let Some(element) = elements.first()
            && let Some(dropping) = self.glue_drop(element, span)?
        {
            let Some(element_proof) = proof.nested.first() else {
                self.module.error(
                    span,
                    "rydshift: a call of `Clone` or `Default` without its impl",
                );
                return None;
            };
            let cloning = self.module.witness_type(element_proof, span)?;
            let vector = self.ty(&proof.trait_ref.self_ty, span)?;
            let Some(value) = self.operands(arguments.iter(), out)?.into_iter().next() else {
                self.module
                    .error(span, "rydshift: a method of a vector without the vector");
                return None;
            };
            return Some(
                SwiftExpression::TypeName(vector)
                    .member("cloned")
                    .call(vec![
                        value.member("elements"),
                        SwiftExpression::Metatype(cloning),
                        dropping,
                    ])
                    .tried(),
            );
        }
        if let Type::Tuple(fields) = &proof.trait_ref.self_ty
            && self.module.drops_partial_clones(fields, span)?
        {
            return self.tuple_clone(proof, fields, arguments, span, out);
        }
        let witness = self.witness(proof, span)?;
        let values = self.operands(arguments.iter(), out)?;
        Some(witness.member(method).call(values).tried())
    }

    /// The clone of a tuple whose fields have glue: each field's clone held in turn, and those
    /// made dropped, last first, as one after them panics, as the tuple Rust builds drops them.
    fn tuple_clone(
        &mut self,
        proof: &Proof,
        fields: &[Type],
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(value) = self.operands(arguments.iter(), out)?.into_iter().next() else {
            self.module
                .error(span, "rydshift: a clone without the value it clones");
            return None;
        };
        let source = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        let mut made: Vec<(String, Option<SwiftExpression>)> = Vec::new();
        for (index, field) in fields.iter().enumerate() {
            let Some(nested) = proof.nested.get(index) else {
                self.module.error(
                    span,
                    "rydshift: a call of `Clone` or `Default` without its impl",
                );
                return None;
            };
            let witness = self.module.witness_type(nested, span)?;
            let cloned = SwiftExpression::TypeName(witness)
                .member("clone")
                .call(vec![tuple_field(source.clone(), index, false)])
                .tried();
            let name = self.fresh("cloned");
            let ty = Some(self.ty(field, span)?);
            let drops: Vec<Statement> = made
                .iter()
                .rev()
                .filter_map(|(held, dropping)| {
                    let dropping = dropping.clone()?;
                    Some(Statement::Expression(
                        dropping
                            .call(vec![SwiftExpression::Name(held.clone())])
                            .tried(),
                    ))
                })
                .collect();
            if drops.is_empty() {
                out.push(Statement::Let {
                    name: name.clone(),
                    ty,
                    value: Some(cloned),
                });
            } else {
                let panic = self.fresh("panic");
                out.push(Statement::Let {
                    name: name.clone(),
                    ty,
                    value: None,
                });
                out.push(Statement::Do {
                    label: None,
                    body: vec![Statement::Assign {
                        target: SwiftExpression::Name(name.clone()),
                        value: cloned,
                    }],
                    catch: Some(Catch {
                        name: panic.clone(),
                        thrown: panic_type(),
                        body: self.unwinding_catch(&panic, drops),
                    }),
                });
            }
            let dropping = self.glue_drop(field, span)?;
            made.push((name, dropping));
        }
        Some(SwiftExpression::Tuple(
            made.into_iter()
                .map(|(name, _)| SwiftExpression::Name(name))
                .collect(),
        ))
    }
}

impl SwiftCodegen<'_> {
    /// Whether a clone of a tuple of `fields` drops a clone it made as a later field's panics.
    pub(crate) fn drops_partial_clones(&self, fields: &[Type], span: SpanId) -> Option<bool> {
        let Some((_, made_before)) = fields.split_last() else {
            return Some(false);
        };
        for field in made_before {
            if self.has_glue(field, span)? {
                return Some(true);
            }
        }
        Some(false)
    }
}
