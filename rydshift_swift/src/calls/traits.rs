//! Methods of the standard library's traits, called by name: `Index::index`, `From::from`,
//! `ToString::to_string` and their kin, by the impl their proof selects.

use rydshift_ir::call::{Call, StdTraitMethod, StdTraitMethodName};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::translation::Bounds;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};

/// Whether `ty`, a type behind any references, is text: a `str` or a `String`.
fn text(ty: &Type) -> bool {
    matches!(
        ty.peel_references(),
        Type::Str | Type::Std(StdType::String, _)
    )
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn std_trait_method(
        &mut self,
        method: StdTraitMethod,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let self_type = call.type_arguments.first();
        match method.method {
            StdTraitMethodName::Index | StdTraitMethodName::IndexMut => {
                let [base, index] = arguments else {
                    self.module.error(
                        span,
                        "rydshift: an index with other than a base and a position",
                    );
                    return None;
                };
                let element = self.indexed(base, index, span, out)?;
                if method.method == StdTraitMethodName::Index {
                    return Some(element);
                }
                self.borrowed_place(element, &base.ty, span)
            }
            StdTraitMethodName::From | StdTraitMethodName::Into => {
                let target = match method.method {
                    StdTraitMethodName::From => self_type,
                    _ => call.type_arguments.get(1),
                };
                let value = self.one(arguments, span, out)?;
                match target {
                    Some(Type::Std(StdType::String, _))
                        if arguments.first().is_some_and(|argument| text(&argument.ty)) =>
                    {
                        Some(self.owned_text(value, arguments.first().map(|argument| &argument.ty)))
                    }
                    _ => self
                        .module
                        .unsupported(Some(span), "this conversion of the standard library's"),
                }
            }
            StdTraitMethodName::ToString | StdTraitMethodName::ToOwned
                if self_type.is_some_and(text) =>
            {
                let value = self.one(arguments, span, out)?;
                Some(self.owned_text(value, self_type))
            }
            StdTraitMethodName::ToString => {
                let Some(display) = call.proofs.first().and_then(|proof| proof.nested.first())
                else {
                    return self
                        .module
                        .unsupported(Some(span), "`to_string` without the `Display` it writes by");
                };
                let witness = self.module.witness_type(display, span)?;
                let value = self.one(arguments, span, out)?;
                Some(
                    Runtime::RustString
                        .value()
                        .member("displayed")
                        .call(vec![value, SwiftExpression::Metatype(witness)])
                        .tried(),
                )
            }
            StdTraitMethodName::Deref | StdTraitMethodName::DerefMut
                if matches!(self_type, Some(Type::Std(StdType::String, _))) =>
            {
                Some(self.one(arguments, span, out)?.member("str"))
            }
            StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::TryFrom
            | StdTraitMethodName::TryInto
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::Hash
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::RangeBounds(_) => self.module.unsupported(
                Some(span),
                &format!(
                    "the standard library's `{:?}::{:?}`",
                    method.trait_id, method.method
                ),
            ),
        }
    }

    /// A `String` of `value`, text of the type `ty`: a copy of a `str`'s bytes, or of a
    /// `String`'s.
    fn owned_text(&self, value: SwiftExpression, ty: Option<&Type>) -> SwiftExpression {
        let text =
            if ty.is_some_and(|ty| matches!(ty.peel_references(), Type::Std(StdType::String, _))) {
                value.member("str")
            } else {
                value
            };
        Runtime::RustString.value().call(vec![text])
    }

    /// The element of `base`, a vector or an array, at `index`: checked to be in bounds as
    /// Rust's indexing is, unless the item takes the author's word that it is.
    pub(crate) fn indexed(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::Int(_) = index.ty.peel_references() else {
            return self.module.unsupported(Some(span), "an index by a range");
        };
        let indexed = base.ty.peel_references();
        let vector = matches!(indexed, Type::Std(StdType::Vec, _));
        if !vector && !matches!(indexed, Type::Array { .. }) {
            return self.module.unsupported(Some(span), "an index of this type");
        }
        let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
        let (Some(base), Some(position)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: an index with other than a base and a position",
            );
            return None;
        };
        let base = self.spill(base, out);
        let elements = if vector {
            base.clone().member("elements")
        } else {
            base.clone()
        };
        let checked = match self.module.decided(self.item).bounds {
            Bounds::Checked => Runtime::Bounds
                .value()
                .member("checked")
                .call(vec![position, elements.clone().member("count")])
                .tried(),
            Bounds::Unchecked => {
                SwiftExpression::TypeName(SwiftType::named("Swift", &["Int"])).call(vec![position])
            }
        };
        let position = self.spill(checked, out);
        Some(SwiftExpression::Subscript {
            base: Box::new(elements),
            index: Box::new(position),
        })
    }

    /// A `&mut` of `place`, an element of a value of `ty`, which the program changes there.
    fn borrowed_place(
        &mut self,
        place: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let element = if let Type::Std(StdType::Vec, arguments) = ty.peel_references() {
            arguments.first()
        } else if let Type::Array { element, .. } = ty.peel_references() {
            Some(element.as_ref())
        } else {
            None
        };
        let Some(element) = element else {
            return self
                .module
                .unsupported(Some(span), "a mutable index of this type");
        };
        let element_type = self.ty(element, span)?;
        let written = self.fresh("written");
        Some(SwiftExpression::Call {
            callee: Box::new(Runtime::MutRef.value()),
            arguments: vec![
                Argument {
                    label: Some("get".to_owned()),
                    value: SwiftExpression::Closure {
                        params: Vec::new(),
                        throws: None,
                        output: element_type.clone(),
                        body: vec![Statement::Return(Some(place.clone()))],
                    },
                },
                Argument {
                    label: Some("set".to_owned()),
                    value: SwiftExpression::Closure {
                        params: vec![(written.clone(), element_type)],
                        throws: None,
                        output: SwiftType::unit(),
                        body: vec![Statement::Assign {
                            target: place,
                            value: SwiftExpression::Name(written),
                        }],
                    },
                },
            ],
        })
    }
}
