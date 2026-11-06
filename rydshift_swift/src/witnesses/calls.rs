//! Calls of the methods of the standard library's traits through the witness of the impl their
//! proof selects: an impl a bound hands in or the crate writes, whose witness has its methods,
//! and the runtime's witness of a view, of the ends of a range and of a type's identity.

use rydshift_ir::call::{Call, Proof, ProofSource, RangeBoundsMethod, StdTraitMethodName, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::Written;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Cast, Expression as SwiftExpression, Literal, Statement};
use crate::types::{changed_in_place, yielded};

/// Whether the impl `proof` selects is one a bound hands in or the crate writes, whose methods
/// its witness has.
pub(crate) fn handed(proof: &Proof) -> bool {
    matches!(
        proof.source,
        ProofSource::Local(_)
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
    )
}

/// The name of `method` in the runtime's protocol of its trait, where a call goes through one.
fn witnessed_name(method: StdTraitMethodName) -> Option<&'static str> {
    Some(match method {
        StdTraitMethodName::From => "from",
        StdTraitMethodName::Into => "into",
        StdTraitMethodName::TryFrom => "tryFrom",
        StdTraitMethodName::TryInto => "tryInto",
        StdTraitMethodName::FromStr => "fromStr",
        StdTraitMethodName::ToString => "toString",
        StdTraitMethodName::ToOwned => "toOwned",
        StdTraitMethodName::Deref => "deref",
        StdTraitMethodName::DerefMut => "derefMut",
        StdTraitMethodName::Index => "index",
        StdTraitMethodName::IndexMut => "indexMut",
        StdTraitMethodName::IntoIterator => "intoIter",
        StdTraitMethodName::View(ViewTrait::AsRef) => "asRef",
        StdTraitMethodName::View(ViewTrait::AsMut) => "asMut",
        StdTraitMethodName::View(ViewTrait::Borrow) => "borrow",
        StdTraitMethodName::View(ViewTrait::BorrowMut) => "borrowMut",
        StdTraitMethodName::FromIterator => "fromIter",
        StdTraitMethodName::Sum => "sum",
        StdTraitMethodName::Product => "product",
        StdTraitMethodName::Extend => "extend",
        StdTraitMethodName::Source => "source",
        StdTraitMethodName::Write(Written::Arguments) => "writeFmt",
        StdTraitMethodName::Write(Written::Text) => "writeStr",
        StdTraitMethodName::Write(Written::Char) => "writeChar",
        StdTraitMethodName::RangeBounds(RangeBoundsMethod::StartBound) => "startBound",
        StdTraitMethodName::RangeBounds(RangeBoundsMethod::EndBound) => "endBound",
        StdTraitMethodName::RangeBounds(RangeBoundsMethod::Contains) => "contains",
        StdTraitMethodName::Hash
        | StdTraitMethodName::Format(_)
        | StdTraitMethodName::TypeId
        | StdTraitMethodName::Hasher(_) => return None,
    })
}

/// Whether `method` takes what it is made of or takes in as an iterable, or as an iterator.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Taking {
    Iterable,
    Iterator,
}

impl Taking {
    fn of(method: StdTraitMethodName) -> Option<Taking> {
        match method {
            StdTraitMethodName::FromIterator | StdTraitMethodName::Extend => Some(Taking::Iterable),
            StdTraitMethodName::Sum | StdTraitMethodName::Product => Some(Taking::Iterator),
            StdTraitMethodName::From
            | StdTraitMethodName::Into
            | StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::IndexMut
            | StdTraitMethodName::TryFrom
            | StdTraitMethodName::TryInto
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::Index
            | StdTraitMethodName::Hash
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::Write(_)
            | StdTraitMethodName::RangeBounds(_) => None,
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// A call of `method` through the witness of the impl it is of, where it goes through one:
    /// an impl a bound hands in or the crate writes, which the witness's method is, and a view,
    /// the ends of a range or a type's identity of the standard library's, which its runtime
    /// witness is. Nothing within where it does not.
    pub(crate) fn witnessed_call(
        &mut self,
        method: StdTraitMethodName,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let Some(proof) = call.proofs.first() else {
            return Some(None);
        };
        if method == StdTraitMethodName::TypeId {
            return self.type_id_of(proof, arguments, span, out).map(Some);
        }
        let Some(name) = witnessed_name(method) else {
            return Some(None);
        };
        let nested_handed = move |trait_id: StdTrait| -> Option<&'ir Proof> {
            proof.nested.iter().find(|nested| {
                nested.trait_ref.trait_id == TraitId::Std(trait_id) && handed(nested)
            })
        };
        let bound = matches!(
            proof.source,
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
        );
        let forwarded_write = matches!(method, StdTraitMethodName::Write(_))
            && matches!(
                proof.trait_ref.self_ty,
                rydshift_ir::types::Type::Reference { mutable: true, .. }
            );
        let (proof, name) = if method == StdTraitMethodName::Source {
            // An error's source is the object's or the impl's own (`error_source`), but for a
            // bound's, which its witness gives.
            if !bound {
                return Some(None);
            }
            (proof, name)
        } else if handed(proof) || matches!(method, StdTraitMethodName::RangeBounds(_)) {
            (proof, name)
        } else if let StdTraitMethodName::View(view) = method
            && (!view.mutable() || !call.type_arguments.first().is_some_and(changed_in_place))
        {
            // A view of the standard library's is its runtime witness, which takes a mutable
            // one's place as a `MutRef`: a `&mut` of an object of the runtime's is the object.
            (proof, name)
        } else if method == StdTraitMethodName::Into
            && let Some(from) = nested_handed(StdTrait::From)
        {
            // The standard library's `Into` is the `From` it is bound by, and its `TryInto` the
            // `TryFrom`; the location `Into` tracks is handed to nothing, as `from` takes none.
            self.caller_consumed = true;
            (from, "from")
        } else if method == StdTraitMethodName::TryInto
            && let Some(from) = nested_handed(StdTrait::TryFrom)
        {
            self.caller_consumed = true;
            (from, "tryFrom")
        } else if matches!(method, StdTraitMethodName::Write(_))
            && let Some(writing) = proof
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::FmtWrite))
        {
            (writing, name)
        } else {
            return Some(None);
        };
        let mut values = self.operands(arguments.iter(), out)?;
        if forwarded_write && let Some(writer) = values.first_mut() {
            *writer = writer.clone().member("value");
        }
        // What makes a collection, a sum or a product, or extends one, is handed how what it takes
        // is iterated.
        if let Some(taking) = Taking::of(method) {
            let (Some(taken), Some(value)) = (call.proofs.get(1), values.pop()) else {
                self.module.error(
                    span,
                    "rydshift: a collection, a sum or a product made by an impl without what it takes",
                );
                return None;
            };
            let value = self.iterated_by(value, taken, taking, span)?;
            values.push(value);
            values.push(SwiftExpression::Metatype(
                self.module.witness_type(taken, span)?,
            ));
        }
        // Generic code hands `to_owned` no drop of what a clone that panics leaves made: the
        // witnesses it is handed have nothing to drop there.
        if method == StdTraitMethodName::ToOwned {
            values.push(SwiftExpression::Literal(Literal::Nil));
        }
        // `contains` compares the start with the item and the item with the end.
        if method == StdTraitMethodName::RangeBounds(RangeBoundsMethod::Contains) {
            let (Some(start), Some(end)) = (call.proofs.get(1), call.proofs.get(2)) else {
                self.module
                    .error(span, "rydshift: `contains` without its comparisons");
                return None;
            };
            for compared in [start, end] {
                values.push(SwiftExpression::Metatype(
                    self.module.witness_type(compared, span)?,
                ));
            }
        }
        Some(Some(
            self.witness(proof, span)?.member(name).call(values).tried(),
        ))
    }

    /// `value`, what a collection, a sum or a product is made of or a collection takes in, as the
    /// impl `taken` hands it. The impl drops it, and the iterator it makes of it, through the
    /// witness it is handed with it.
    fn iterated_by(
        &self,
        value: SwiftExpression,
        taken: &Proof,
        taking: Taking,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        // A standard iterator is stepped by the runtime's witness of an `Iter` of its items.
        let held = &taken.trait_ref.self_ty;
        if taking == Taking::Iterator
            && let Some(item) = yielded(held)
        {
            let stepped = Runtime::Iter.ty(vec![self.module.swift_type(&item, Some(span))?]);
            if self.module.swift_type(held, Some(span))? != stepped {
                return Some(SwiftExpression::Cast {
                    value: Box::new(value),
                    ty: stepped,
                    cast: Cast::Up,
                });
            }
        }
        Some(value)
    }

    /// `Any::type_id` of what `arguments` borrows: the identity the witness of `proof` gives,
    /// once what is borrowed is evaluated.
    fn type_id_of(
        &mut self,
        proof: &Proof,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let ProofSource::Vtable { .. } = proof.source {
            return self.object_type_id(proof, arguments, span, out);
        }
        for value in self.operands(arguments.iter(), out)? {
            out.push(Statement::Assign {
                target: SwiftExpression::name("_"),
                value,
            });
        }
        self.identity(proof, span)
    }

    /// The identity of the type `proof` proves `Any` of, which its witness gives.
    fn identity(&self, proof: &Proof, span: SpanId) -> Option<SwiftExpression> {
        Some(self.witness(proof, span)?.member("typeId").call(Vec::new()))
    }
}
