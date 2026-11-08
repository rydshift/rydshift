//! A sum or a product into an option or a result of what no number's operations make: Rust's
//! `try_process`, which hands a shunt of the items' payloads to what makes the total, the impl of
//! the crate's or a bound's, or another option's or result's, and drops that total where an item
//! ended it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::cells::GuardMember;
use super::super::runtime::ordering::TraitMethod;
use super::numeric::Numeric;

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
        let (shunted, held) = if let Type::Std(StdType::Option, parts) = output.peel_references() {
            (Shunted::Some, parts.first()?)
        } else if let Type::Std(StdType::Result, parts) = output.peel_references() {
            (Shunted::Ok, parts.first()?)
        } else {
            return None;
        };
        let Some(Type::Std(StdType::Option | StdType::Result, parts)) =
            item.map(Type::peel_references)
        else {
            return None;
        };
        let payload = parts.first()?;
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
        let payloads = "payloads";
        let total = self.total_of(
            function,
            self.js.ident(payloads),
            held,
            payload,
            inner,
            span,
        )?;
        let gather = self.js.arrow_expr(
            vec![JsParam {
                name: payloads.to_string(),
                ty: Some(self.compile_type(&Type::Std(StdType::Iterator, vec![payload.clone()]))),
                optional: false,
            }],
            total,
        );
        let mut arguments = vec![iterator, gather];
        arguments.extend(self.drop_function(held));
        // Named, as an option of options leaves nothing to infer them from.
        let mut type_arguments = vec![self.compile_type(payload)];
        if let (Shunted::Ok, Type::Std(_, parts)) = (shunted, output.peel_references()) {
            type_arguments.extend(parts.get(1).map(|error| self.compile_type(error)));
        }
        type_arguments.push(self.compile_type(held));
        Some(self.js.call_typed(
            self.runtime_member(RuntimeValue::Iter, shunted.as_str()),
            type_arguments,
            arguments,
        ))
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
        let stepped = Type::Std(StdType::Iterator, vec![item.clone()]);
        let iterating = Proof {
            trait_ref: TraitRef {
                trait_id: TraitId::Std(StdTrait::Iterator),
                self_ty: stepped.clone(),
                arguments: Vec::new(),
            },
            source: ProofSource::Standard,
            type_arguments: Vec::new(),
            const_arguments: Vec::new(),
            nested: Vec::new(),
            supertraits: Vec::new(),
            layouts: None,
            eq: rydshift_ir::call::EqCapability::No,
            trusted: rydshift_ir::call::TrustedCapability::No,
        };
        // The shunt owns the iterator it shunts, which its drop drops what that still holds of.
        let arguments = vec![
            iterator,
            self.iterator_record(&iterating, span)?,
            self.runtime_member(RuntimeValue::Iter, GuardMember::Drop.as_str()),
        ];
        let method = if function == IterFunction::Sum {
            TraitMethod::Sum
        } else {
            TraitMethod::Product
        };
        Some(
            self.js
                .call(self.js.member(record, method.as_str()), arguments),
        )
    }
}
