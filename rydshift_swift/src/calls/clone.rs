//! `Clone::clone` and `Default::default`, by the impl their proof selects.

use rydshift_ir::call::{Call, Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::clone::CloneFunction;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::Type;
use rydshift_ir::types::clone_from::StdCloneFrom;

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::expressions::tuple_field;
use crate::body::locations::std_location;
use crate::runtime::thrown::panic_type;
use crate::swift::{Argument, Catch, Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;
use rydshift_ir::located::handed_location;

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
                return self.clone_from(proof, arguments, handed_location(call), span, out);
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
            self.caller_consumed |= handed_location(call).is_some();
            let Some(element_proof) = proof.nested.first() else {
                self.module.error(
                    span,
                    "rydshift: a call of `Clone` or `Default` without its impl",
                );
                return None;
            };
            let cloning = self.module.witness_type(element_proof, span)?;
            let Some(value) = self.operands(arguments.iter(), out)?.into_iter().next() else {
                self.module
                    .error(span, "rydshift: a method of a vector without the vector");
                return None;
            };
            return Some(
                value
                    .member("clone")
                    .call(vec![SwiftExpression::Metatype(cloning), dropping])
                    .tried(),
            );
        }
        if let Type::Tuple(fields) = &proof.trait_ref.self_ty
            && self.module.drops_partial_clones(fields, span)?
        {
            self.caller_consumed |= handed_location(call).is_some();
            return self.tuple_clone(proof, fields, arguments, span, out);
        }
        let witness = self.witness(proof, span)?;
        let values = self.operands(arguments.iter(), out)?;
        Some(witness.member(method).call(values).tried())
    }

    /// `clone_from`'s default, `*self = source.clone()`: the clone replaces the target, then the
    /// old target is dropped. If that drop unwinds, the clone remains installed in the target.
    fn clone_from(
        &mut self,
        proof: &'ir Proof,
        arguments: &'ir [Expression],
        caller: Option<rydshift_ir::symbol::CallerLocation>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let [target, source] = arguments else {
            self.module.error(
                span,
                "rydshift: `clone_from` without its place and what it clones",
            );
            return None;
        };
        let Type::Reference {
            mutable: true,
            pointee,
        } = &target.ty
        else {
            self.module.error(
                span,
                "rydshift: `clone_from` without its place and what it clones",
            );
            return None;
        };
        let drops = self.module.has_glue(pointee, span)?;
        let object = mutable_reference_is_object(pointee);
        // These take what replaces them in place; a deque's own `clone_from` keeps where its
        // ring starts, which a clone does not.
        let object_uses_witness = object
            && !matches!(
                **pointee,
                Type::Std(
                    StdType::Vec
                        | StdType::String
                        | StdType::Box
                        | StdType::HashMap
                        | StdType::HashSet
                        | StdType::BTreeMap
                        | StdType::BTreeSet,
                    _
                )
            );
        if !self.module.clones_from_by_default(proof) || object_uses_witness {
            let witness = self.witness(proof, span)?;
            let mut values = self.operands([target, source].into_iter(), out)?;
            if object {
                let place = values.first_mut()?;
                *place = self.object_reference(place.clone(), pointee, span)?;
            }
            let called = witness.member("cloneFrom").call(values).tried();
            let called = match caller {
                Some(caller) => self.hand_runtime_caller(called, caller, span)?,
                None => called,
            };
            out.push(Statement::Expression(called));
            return Some(SwiftExpression::Tuple(Vec::new()));
        }
        let witness = self.witness(proof, span)?;
        let mut values = self
            .operands([target, source].into_iter(), out)?
            .into_iter();
        let (Some(place), Some(cloned)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: `clone_from` without its place and what it clones",
            );
            return None;
        };
        let place = if self.settled(&place) {
            place
        } else {
            self.spill(place, out)
        };
        let clone = witness.member("clone").call(vec![cloned]).tried();
        let clone = match caller {
            Some(caller) => self.hand_runtime_caller(clone, caller, span)?,
            None => clone,
        };
        if drops {
            let replacement = self.fresh("cloned");
            out.push(Statement::Let {
                name: replacement.clone(),
                ty: Some(self.ty(pointee, span)?),
                value: Some(clone),
            });
            let old = self.fresh("replaced");
            out.push(Statement::Let {
                name: old.clone(),
                ty: Some(self.ty(pointee, span)?),
                value: Some(if object {
                    place
                        .clone()
                        .member("replace")
                        .call_labelled("with", SwiftExpression::name(&replacement))
                } else {
                    place.clone().member("value")
                }),
            });
            if !object {
                out.push(Statement::Assign {
                    target: place.member("value"),
                    value: SwiftExpression::name(&replacement),
                });
            }
            out.extend(
                self.module
                    .drop_value(pointee, SwiftExpression::name(&old), span)?,
            );
        } else {
            out.push(if object {
                Statement::Assign {
                    target: SwiftExpression::name("_"),
                    value: place.member("replace").call_labelled("with", clone),
                }
            } else {
                Statement::Assign {
                    target: place.member("value"),
                    value: clone,
                }
            });
        }
        Some(SwiftExpression::Tuple(Vec::new()))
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
        self.clone_tuple_value(proof, fields, source, span, out)
    }

    /// Clone the tuple `source` field by field, dropping fields already cloned if a later clone
    /// panics.
    pub(crate) fn clone_tuple_value(
        &mut self,
        proof: &Proof,
        fields: &[Type],
        source: SwiftExpression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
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
            // Rust's tuple clone, the compiler's own, reports its fields' clones at its site.
            let cloned = SwiftExpression::TypeName(witness)
                .member("clone")
                .call_with(vec![
                    Argument::unlabelled(tuple_field(source.clone(), index, false)),
                    Argument {
                        label: Some("at".to_owned()),
                        value: std_location(StdPanicSite::Library(LibrarySite::TupleCloneField)),
                    },
                ])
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
    /// Whether `clone_from` by the impl `proof` selects is its default, `*self = source.clone()`:
    /// an impl of the crate's that writes none, or the standard library's of a type it holds
    /// nothing of the crate's in, whose own `clone_from` does nothing a program can tell apart.
    pub(crate) fn clones_from_by_default(&self, proof: &Proof) -> bool {
        match &proof.source {
            ProofSource::Local(symbol) => {
                let context = self.context;
                context
                    .index
                    .implementation(*symbol)
                    .is_some_and(|implementation| {
                        !implementation.functions.iter().any(|function| {
                            context
                                .index
                                .item_name(context.krate, function.symbol)
                                .as_deref()
                                == Some("clone_from")
                        })
                    })
            }
            ProofSource::Standard | ProofSource::Builtin => {
                proof.trait_ref.self_ty.std_clone_from() == StdCloneFrom::Provided
            }
            ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => false,
        }
    }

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

/// Whether `ty` holds nothing but the standard library's types and primitives, whose `Clone`
/// runs no code of the crate's.
fn standard_only(ty: &Type) -> bool {
    match ty {
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_) => true,
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            standard_only(pointee)
        }
        Type::Tuple(fields) => fields.iter().all(standard_only),
        Type::Array { element, .. } | Type::Slice(element) => standard_only(element),
        Type::Std(_, arguments) => arguments.iter().all(standard_only),
        Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => false,
    }
}
