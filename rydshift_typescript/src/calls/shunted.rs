//! A sum, a product or a collection into an option or a result of what no number's operations or
//! standard collection make: Rust's `try_process`, which hands a shunt of the items' payloads to
//! what makes the total or gathers them, the impl of the crate's or a bound's, or another option's
//! or result's, and drops what it made where an item ended it.

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_sites::IteratorsSite;
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::{Type, Tys};

use super::super::TsCodegen;
use super::super::format::StdCall;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::cells::GuardMember;
use super::super::runtime::trait_records::TraitMethod;
use super::accumulation::records::{gathering_type, type_operand};
use super::numeric::Numeric;
use super::std_trait_items::from_iterator_item;

/// What the runtime's `Iter` namespace makes a shunted total with.
#[derive(Clone, Copy)]
enum Shunted {
    /// Of options, ended at the first `None`.
    Some,
    /// Of results, ended at the first `Err`.
    Ok,
}

impl Shunted {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Some => "shuntedSome",
            Self::Ok => "shuntedOk",
        }
    }
}

/// The parameter of what a shunt hands what gathers its payloads.
const PAYLOADS: &str = "payloads";

/// What a shunt into `output`, an option or a result, of `item`s, options or results, is made
/// with: which shunt, what `output` holds where no item ends it, and what each item holds.
fn shunt_parts<'t>(output: &'t Type, item: &'t Type) -> Option<(Shunted, &'t Type, &'t Type)> {
    let (shunted, held) = if let Type::Std(StdType::Option, parts) = output.peel_references() {
        (Shunted::Some, parts.first()?)
    } else if let Type::Std(StdType::Result, parts) = output.peel_references() {
        (Shunted::Ok, parts.first()?)
    } else {
        return None;
    };
    let Type::Std(StdType::Option | StdType::Result, parts) = item.peel_references() else {
        return None;
    };
    Some((shunted, held, parts.first()?))
}

/// Whether a sum or a product into `output` is made by a shunt of what an option or a result
/// holds, as no number's or duration's operations make it.
pub(crate) fn shunted(output: &Type) -> bool {
    let Type::Std(StdType::Option | StdType::Result, parts) = output.peel_references() else {
        return false;
    };
    !matches!(
        parts.first(),
        Some(
            Type::Int(_)
                | Type::Float(_)
                | Type::Std(
                    StdType::Duration | StdType::Wrapping | StdType::Saturating,
                    _
                )
        )
    )
}

impl<'a> TsCodegen<'_, 'a> {
    /// `function`, a sum or a product, of `iterator`, whose items are `item`s, into `output`, an
    /// option or a result, by the impl `proof` selects: none where `output` is neither, or a
    /// number's operations make it.
    pub(super) fn shunted_total(
        &self,
        function: IterFunction,
        iterator: JsExpression<'a>,
        output: &Type,
        item: Option<&Type>,
        proof: Option<&Proof>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let item = item?;
        let (shunted, held, payload) = shunt_parts(output, item)?;
        let accumulating = TraitId::Std(if function == IterFunction::Sum {
            StdTrait::Sum
        } else {
            StdTrait::Product
        });
        let inner = proof.and_then(|proof| {
            proof
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == accumulating)
        });
        let body = self.collect(|| {
            if let Some(total) = self.total_of(
                function,
                self.js.ident(PAYLOADS),
                held,
                payload,
                inner,
                span,
            ) {
                self.push(self.js.ret(Some(total)));
            }
        });
        let stepped = Type::Std(
            StdType::Iterator,
            Tys::new(vec![payload.clone(), item.clone()]),
        );
        Some(self.shunt_call(shunted, iterator, output, (held, payload, &stepped), body))
    }

    /// `from_iter` of the standard library's impl `proofs` selects first, into an option or a
    /// result of what no standard collection is, of the iterable `arguments` hands; rejected
    /// where `method` is another, or the impl is not one of those.
    pub(super) fn shunted_from_iter(
        &self,
        method: StdTraitMethodName,
        proofs: &[Proof],
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let shunted = || {
            let proof = proofs
                .first()
                .filter(|_| method == StdTraitMethodName::FromIterator)?;
            let element = proof.trait_ref.types().next()?;
            shunt_parts(&proof.trait_ref.self_ty, element)?;
            let taken = arguments.first()?;
            let impls: Vec<Proof> = proof
                .nested
                .iter()
                .chain(proofs.get(1..).unwrap_or_default())
                .cloned()
                .collect();
            let iterable = self.operands(arguments).into_iter().next()?;
            let iterator = self.stepped_iterator(iterable, &taken.ty, &impls, span);
            self.shunted_collection(iterator, &proof.trait_ref.self_ty, element, proof, span)
        };
        shunted().unwrap_or_else(|| {
            self.rejected(
                span,
                "rydshift: this impl of a standard trait is not generated",
            )
        })
    }

    /// `iterator`, a runtime iterator of `element`s, options or results, gathered into
    /// `collected`, an option or a result of what no standard collection is, as Rust's
    /// `try_process` gathers it: a shunt of the payloads handed to the `FromIterator` of what
    /// `collected` holds, which `proof`, the impl's, nests.
    pub(crate) fn shunted_collection(
        &self,
        iterator: JsExpression<'a>,
        collected: &Type,
        element: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let (shunted, held, payload) = shunt_parts(collected, element)?;
        let inner = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::FromIterator));
        // The shunt yields payloads and owns the items of its source it has not read.
        let stepped = Type::Std(
            StdType::Iterator,
            Tys::new(vec![payload.clone(), element.clone()]),
        );
        let body = self.collect(|| {
            if let Some(made) = self.gathered_payloads(held, &stepped, inner, span) {
                self.push(self.js.ret(Some(made)));
            }
        });
        Some(self.shunt_call(
            shunted,
            iterator,
            collected,
            (held, payload, &stepped),
            body,
        ))
    }

    /// What the shunt, an iterator of type `stepped`, gathers into `held` by: `inner`, an impl of
    /// the crate's or a bound's, another shunt, the standard library's collection, or else the
    /// record of the standard library's impl, as a tuple's.
    fn gathered_payloads(
        &self,
        held: &Type,
        stepped: &Type,
        inner: Option<&Proof>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let payload = stepped.iterator_item()?;
        if let Some(inner) = inner
            && !matches!(inner.source, ProofSource::Standard | ProofSource::Builtin)
        {
            return self.impl_collection(stepped, inner, span);
        }
        if let Some(inner) = inner
            && let Some(nested_element) = inner.trait_ref.types().next()
            && shunt_parts(held, nested_element).is_some()
        {
            return self.shunted_collection(
                self.js.ident(PAYLOADS),
                held,
                nested_element,
                inner,
                span,
            );
        }
        let Some(item) = from_iterator_item(held, payload) else {
            let Some(inner) = inner else {
                self.error(
                    span,
                    "rydshift: an option or a result gathered without the impl of what it holds",
                );
                return None;
            };
            return self.impl_collection(stepped, inner, span);
        };
        let gathered = self.std_call_with(
            StdCall {
                item,
                impls: inner.map_or(&[], |inner| &inner.nested),
                layouts: inner.and_then(|inner| inner.layouts),
                caller: None,
                site: None,
            },
            &[&type_operand(stepped.clone(), span)],
            gathering_type(held).as_ref().unwrap_or(held),
            span,
            vec![self.js.ident(PAYLOADS)],
        );
        Some(self.gathered_as(held, gathered))
    }

    /// `from_iter` of the record of the impl `proof` names, handed the shunt, an iterator of type
    /// `stepped`, with the record of it as the iterable it is and its glue.
    fn impl_collection(
        &self,
        stepped: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let record = self.trait_record(proof, span)?;
        let standard = |trait_id: StdTrait, nested: Vec<Proof>| {
            Proof::standard(
                TraitRef {
                    trait_id: TraitId::Std(trait_id),
                    self_ty: stepped.clone(),
                    arguments: Vec::new(),
                },
                nested,
            )
            .with_overflow(proof.overflow)
        };
        let iterable = standard(
            StdTrait::IntoIterator,
            vec![standard(StdTrait::Iterator, Vec::new())],
        );
        // The shunt owns the iterator it shunts, which its drop drops what that still holds of;
        // `collect` hands `from_iter` its own line.
        let arguments = vec![
            self.js.ident(PAYLOADS),
            self.trait_record(&iterable, span)?,
            self.std_location(StdPanicSite::Iterators(IteratorsSite::CollectFromIter)),
            self.runtime_member(RuntimeValue::Iter, GuardMember::Drop.as_str()),
        ];
        // What it takes and what that makes an iterator of are the shunt itself.
        let taken = self.compile_type(stepped);
        Some(self.js.call_typed(
            self.js.member(record, TraitMethod::FromIter.as_str()),
            vec![taken, self.compile_type(stepped)],
            arguments,
        ))
    }

    /// A call of the runtime's shunt `shunted` of `iterator` into `output`, which holds `held`
    /// where no item ended it, of each item's `payload`, gathered by `body`, which returns it.
    fn shunt_call(
        &self,
        shunted: Shunted,
        iterator: JsExpression<'a>,
        output: &Type,
        (held, payload, stepped): (&Type, &Type, &Type),
        body: Vec<Statement<'a>>,
    ) -> JsExpression<'a> {
        let gather = self.js.generic_arrow(
            &[],
            vec![JsParam {
                name: PAYLOADS.to_string(),
                ty: Some(self.compile_type(stepped)),
                optional: false,
            }],
            self.compile_type(held),
            body,
        );
        let mut arguments = vec![iterator, gather];
        arguments.extend(self.drop_function(held));
        // Named, as an option of options leaves nothing to infer them from.
        let mut type_arguments = vec![self.compile_type(payload)];
        if let (Shunted::Ok, Type::Std(_, parts)) = (shunted, output.peel_references()) {
            type_arguments.extend(parts.get(1).map(|error| self.compile_type(error)));
        }
        type_arguments.push(self.compile_type(held));
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Iter, shunted.as_str()),
            type_arguments,
            arguments,
        )
    }

    /// What `function` makes of `iterator`'s items, `item`s, into `output`: a number's or a
    /// duration's operations, an impl's own, or another shunt.
    fn total_of(
        &self,
        function: IterFunction,
        iterator: JsExpression<'a>,
        output: &Type,
        item: &Type,
        proof: Option<&Proof>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        if let Some(proof) = proof
            && !matches!(proof.source, ProofSource::Standard | ProofSource::Builtin)
        {
            return self.impl_total(function, iterator, item, proof, span);
        }
        if matches!(
            output.peel_references(),
            Type::Std(StdType::Option | StdType::Result, _)
        ) {
            return self.shunted_total(function, iterator, output, Some(item), proof, span);
        }
        Some(match self.numeric_consumer(function, output, span)? {
            Numeric::Operations(method, operations) => self.js.call(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                [iterator, operations],
            ),
            Numeric::Durations(summing) => self.js.call(
                self.runtime_member(RuntimeValue::Duration, summing.as_str()),
                [iterator],
            ),
        })
    }

    /// `sum` or `product` of the impl `proof` names, handed `iterator`, a runtime iterator of
    /// `item`s, with its record and its glue.
    fn impl_total(
        &self,
        function: IterFunction,
        iterator: JsExpression<'a>,
        item: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let record = self.trait_record(proof, span)?;
        let stepped = Type::Std(StdType::Iterator, Tys::new(vec![item.clone()]));
        let iterating = Proof::standard(
            TraitRef {
                trait_id: TraitId::Std(StdTrait::Iterator),
                self_ty: stepped.clone(),
                arguments: Vec::new(),
            },
            Vec::new(),
        )
        .with_overflow(proof.overflow);
        // The shunt's `sum` or `product` calls the impl's, where it reports; the shunt owns the
        // iterator it shunts, which its drop drops what that still holds of.
        let (method, site) = if function == IterFunction::Sum {
            (TraitMethod::Sum, IteratorsSite::SumSum)
        } else {
            (TraitMethod::Product, IteratorsSite::ProductProduct)
        };
        let arguments = vec![
            iterator,
            self.iterator_record(&iterating, span)?,
            self.std_location(StdPanicSite::Iterators(site)),
            self.runtime_member(RuntimeValue::Iter, GuardMember::Drop.as_str()),
        ];
        Some(
            self.js
                .call(self.js.member(record, method.as_str()), arguments),
        )
    }
}
