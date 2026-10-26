//! `Vec`, and what `vec!` is made of.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn vec_call(
        &mut self,
        function: VecFunction,
        _call: &'ir Call,
        arguments: &'ir [Expression],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let made = |lowering: &mut Self| -> Option<SwiftExpression> {
            Some(SwiftExpression::TypeName(lowering.ty(ty, span)?))
        };
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let mut receiver = || {
            let receiver = values.next();
            if receiver.is_none() {
                self.module
                    .error(span, "rydshift: a method of a vector without the vector");
            }
            receiver
        };
        Some(match function {
            VecFunction::New => made(self)?.call(Vec::new()),
            VecFunction::WithCapacity => {
                let capacity = receiver()?;
                made(self)?.member("withCapacity").call(vec![capacity])
            }
            // `vec![a, b]` is `into_vec` of a box the array is moved into: the array, which
            // the vector is made of.
            VecFunction::BoxNewUninit => SwiftExpression::Tuple(Vec::new()),
            VecFunction::WriteBoxViaMove => {
                receiver()?;
                let Some(array) = values.next() else {
                    self.module
                        .error(span, "rydshift: a box written with nothing");
                    return None;
                };
                array
            }
            VecFunction::BoxIntoVec => {
                let array = receiver()?;
                made(self)?.call_labelled("elements", array)
            }
            VecFunction::Len => receiver()?.member("len"),
            VecFunction::IsEmpty => receiver()?.member("isEmpty"),
            VecFunction::Push => {
                let vector = receiver()?;
                vector.member("push").call(values.collect())
            }
            VecFunction::Pop => receiver()?.member("pop").call(Vec::new()),
            VecFunction::Clear => receiver()?.member("clear").call(Vec::new()),
            VecFunction::First => receiver()?.member("first").call(Vec::new()),
            VecFunction::Insert => {
                let vector = receiver()?;
                vector.member("insert").call(values.collect()).tried()
            }
            VecFunction::Remove => {
                let vector = receiver()?;
                vector.member("remove").call(values.collect()).tried()
            }
            VecFunction::Truncate => {
                let vector = receiver()?;
                vector.member("truncate").call(values.collect())
            }
            VecFunction::IntoIter
            | VecFunction::BoxNew
            | VecFunction::Iter
            | VecFunction::ToVec
            | VecFunction::AsSlice
            | VecFunction::SwapRemove
            | VecFunction::Dedup
            | VecFunction::DedupByKey
            | VecFunction::Retain
            | VecFunction::Drain
            | VecFunction::Splice
            | VecFunction::Extend
            | VecFunction::ExtendFromSlice
            | VecFunction::SplitOff
            | VecFunction::FromElem
            | VecFunction::Resize
            | VecFunction::ResizeWith
            | VecFunction::RetainMut
            | VecFunction::DedupBy => {
                return self.module.unsupported(
                    Some(span),
                    &format!("the standard library's `Vec::{function:?}`"),
                );
            }
        })
    }
}
