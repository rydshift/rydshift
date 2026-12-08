//! Iterator consumers that build custom tuple fields through `Default` and `Extend`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type, Tys};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::iterator::IterMethod;
use super::super::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// The glue of the items of an iterator generic code holds: what the record of its bound
    /// carries as its `Item`'s, which nothing about the type alone can name.
    pub(super) fn bound_item_glue(
        &self,
        impls: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let bound = impls.iter().find(|bound| {
            bound.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                && matches!(
                    bound.trait_ref.self_ty.peel_references(),
                    Type::Parameter(_) | Type::Projection { .. }
                )
        })?;
        let member =
            self.associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::Item))?;
        Some(self.js.member(self.trait_record(bound, span)?, &member))
    }

    pub(super) fn is_custom_tuple_consumer(&self, function: IterFunction, output: &Type) -> bool {
        matches!(function, IterFunction::Partition | IterFunction::Unzip)
            && matches!(output, Type::Tuple(fields) if fields
                .iter()
                .any(|field| !matches!(field, Type::Std(StdType::Vec, _))))
    }

    pub(super) fn custom_tuple_consumer(
        &self,
        function: IterFunction,
        receiver: JsExpression<'a>,
        arguments: Vec<JsExpression<'a>>,
        impls: &[Proof],
        source: (&[&Expression], &Type),
        span: SpanId,
    ) -> JsExpression<'a> {
        let (source_arguments, output) = source;
        let Type::Tuple(fields) = output else {
            return self.rejected(
                span,
                "rydshift: this impl of a standard trait is not generated",
            );
        };
        let mut defaults = Vec::with_capacity(fields.len());
        let mut extensions = Vec::with_capacity(fields.len());
        let mut parts = Vec::with_capacity(fields.len());
        for field in fields {
            let default = impls.iter().find(|proof| {
                proof.trait_ref.trait_id == TraitId::Std(StdTrait::Default)
                    && proof.trait_ref.self_ty == *field
            });
            let extension = impls.iter().find(|proof| {
                proof.trait_ref.trait_id == TraitId::Std(StdTrait::Extend)
                    && proof.trait_ref.self_ty == *field
            });
            let (Some(default), Some(extension)) = (default, extension) else {
                return self.rejected(
                    span,
                    "rydshift: this impl of a standard trait is not generated",
                );
            };
            parts.extend(extension.trait_ref.types().next().cloned());
            let (Some(default), Some(extension)) = (
                self.trait_record(default, span),
                self.trait_record(extension, span),
            ) else {
                return self.js.undefined();
            };
            defaults.push(
                self.js
                    .call(self.js.member(default, TraitMethod::Default.as_str()), []),
            );
            extensions.push(extension);
        }
        let target = self.js.array(defaults);
        let records = self.js.array(extensions);
        if function == IterFunction::Unzip {
            return self.js.call_typed(
                self.runtime_member(RuntimeValue::Iter, IterMethod::CollectTuple.as_str()),
                vec![
                    self.compile_type(output),
                    self.compile_type(&Type::Tuple(Tys::new(parts.clone()))),
                ],
                [
                    receiver,
                    target,
                    records,
                    self.glues_of(&parts),
                    self.glues_of(fields),
                ],
            );
        }
        let Some(predicate) = arguments.into_iter().next() else {
            return self.rejected(
                span,
                "rydshift: this impl of a standard trait is not generated",
            );
        };
        let mut partitioned = vec![receiver, predicate, target, records];
        let item_glue = self.bound_item_glue(impls, span).or_else(|| {
            source_arguments
                .first()
                .and_then(|iterator| iterator.ty.iterator_item())
                .and_then(|item| self.drop_function(item))
        });
        partitioned.push(item_glue.unwrap_or_else(|| self.js.undefined()));
        partitioned.extend(fields.iter().map(|field| {
            self.drop_function(field)
                .unwrap_or_else(|| self.js.undefined())
        }));
        let Some(item) = source_arguments
            .first()
            .and_then(|iterator| iterator.ty.iterator_item())
            .cloned()
            .or_else(|| self.iterated_item(impls))
            .or_else(|| {
                impls
                    .iter()
                    .find(|proof| {
                        proof.trait_ref.trait_id == TraitId::Std(StdTrait::Extend)
                            && fields
                                .first()
                                .is_some_and(|field| proof.trait_ref.self_ty == *field)
                    })
                    .and_then(|proof| proof.trait_ref.types().next())
                    .cloned()
            })
        else {
            return self.rejected(span, "rydshift: an iterator partition without an item type");
        };
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Iter, IterMethod::PartitionInto.as_str()),
            vec![self.compile_type(output), self.compile_type(&item)],
            partitioned,
        )
    }
}
