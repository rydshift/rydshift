//! What is made of the value that is unsized: an object of it where it lies, which drops it where
//! the pointer owns it, or all of an array as a slice.

use rydshift_ir::call::Proof;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::super::declaration::placed::PLACE_ADDRESS;
use super::super::made::{Made, ObjectImpl, Pointer};
use super::{Reached, Unsizing};
use crate::body::Lowering;
use crate::body::references::mut_ref;
use crate::host::future::PolledBy;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::iterators::{Asked, yielded};
use crate::types::{mutable_reference_is_object, runtime_future_output};

impl Lowering<'_, '_> {
    /// What `unsizing` makes of the value `reached` is.
    pub(super) fn unsized_value(
        &mut self,
        reached: Reached,
        unsizing: &Unsizing<'_>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match unsizing {
            Unsizing::Object {
                implementation,
                owned,
            } => self.object_of_place(&reached, implementation, *owned, span, out),
            Unsizing::Iterator(proofs) => self.placed_iterator(&reached, proofs, span),
            Unsizing::Future(proof, made) => Some(
                self.placed_future(reached, proof, span)?
                    .member("laid")
                    .call(vec![(*made).clone()]),
            ),
            Unsizing::Function(trait_id) => {
                self.placed_function(reached.read, &reached.source, *trait_id, span, out)
            }
            Unsizing::Supertrait {
                object,
                steps,
                viewed,
            } => {
                let glue = reached.owned.then(|| SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    body: vec![Statement::Expression(
                        reached.read.clone().member("drop").call(Vec::new()).tried(),
                    )],
                });
                let inner = self.supertrait_object(reached.read, object, steps, glue, span)?;
                self.opened_upcast(inner, viewed, &reached.target, span, out)
            }
            Unsizing::Called => self.object_function(reached.read, &reached.source, span),
            Unsizing::Slice => Some(SwiftExpression::Whole(Box::new(reached.read))),
        }
    }

    /// The `&mut` of the value `reached` is: the value where it is an object of the runtime's.
    fn placed(&mut self, reached: &Reached, span: SpanId) -> Option<SwiftExpression> {
        if mutable_reference_is_object(&reached.source) {
            return Some(reached.read.clone());
        }
        if let Some(place) = &reached.place {
            return Some(place.clone());
        }
        let written = self.fresh("written");
        Some(mut_ref(
            reached.read.clone(),
            self.ty(&reached.source, span)?,
            written,
        ))
    }

    fn object_of_place(
        &mut self,
        reached: &Reached,
        implementation: &ObjectImpl<'_>,
        owned: Option<&Type>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::TraitObject(object) = &reached.target else {
            return self.not_unsized(span);
        };
        let owning = match owned {
            Some(owned) if reached.owned && self.module.has_glue(owned, span)? => Some(owned),
            Some(_) | None => None,
        };
        let held = match reached.pointer {
            Pointer::Shared => reached.read.clone(),
            Pointer::Boxed | Pointer::Mutable => self.placed(reached, span)?,
        };
        let glue = self.object_glue(owning, reached.read.clone(), span)?;
        let glue = self.spill(glue, out);
        let made = Made {
            concrete: &reached.source,
            pointer: reached.pointer,
            held,
            layout: implementation.layout.clone(),
            glue,
            address: reached
                .place
                .as_ref()
                .filter(|_| reached.lies)
                .map(|place| place.clone().member(PLACE_ADDRESS)),
        };
        self.made_object(
            implementation.principal,
            implementation.proof,
            &made,
            object,
            span,
            out,
        )
    }

    /// The iterator that steps the value `reached` is where it lies: the value itself where it is
    /// an iterator of the runtime's, which changes in place and drops what it owns.
    fn placed_iterator(
        &mut self,
        reached: &Reached,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if yielded(&reached.source).is_some() {
            return Some(reached.read.clone());
        }
        let mutable = !matches!(reached.pointer, Pointer::Shared);
        let borrowed = Type::Reference {
            mutable,
            pointee: Ty::new(reached.source.clone()),
        };
        if !mutable {
            let read = reached.read.clone();
            return self.iterator_asked(read, &borrowed, proofs, Asked::ByObject, span);
        }
        let place = self.placed(reached, span)?;
        let iterator = self.iterator_asked(place, &borrowed, proofs, Asked::ByObject, span)?;
        if !reached.owned || !self.module.has_glue(&reached.source, span)? {
            return Some(iterator);
        }
        let dropping = SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: SwiftType::unit(),
            body: self
                .module
                .drop_value(&reached.source, reached.read.clone(), span)?,
        };
        Some(iterator.member("owning").call(vec![dropping]))
    }

    /// The runtime's future that polls the value `reached` is where it lies: the value itself
    /// where it is one already. Valid Rust polls none behind a shared borrow.
    fn placed_future(
        &mut self,
        reached: Reached,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if runtime_future_output(&reached.source).is_some() {
            return Some(reached.read);
        }
        if matches!(reached.pointer, Pointer::Shared) {
            return Some(
                SwiftExpression::TypeName(self.ty(&reached.target, span)?)
                    .member("observing")
                    .call(vec![reached.read]),
            );
        }
        let place = self.placed(&reached, span)?;
        let polled_by = if reached.owned {
            PolledBy::Placed
        } else {
            PolledBy::Lent
        };
        self.future_argument(
            place,
            &reached.source,
            std::slice::from_ref(proof),
            polled_by,
            span,
        )
    }
}
