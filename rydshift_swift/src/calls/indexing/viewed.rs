//! The shared slice at a range of a slice whose address the crate reads, kept as the `MutSlice`
//! of where it lies.

use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::Type;

use super::ranges::Lent;
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// The shared slice at the range `index` of `base`, a reference to a slice the crate reads
    /// the address of, as the `MutSlice` of where it lies (`body/addressed_references.rs`).
    pub(crate) fn viewed_range(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        caller: Option<CallerLocation>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let location = match caller {
            Some(caller) => Some(self.caller_location(caller, span)?),
            None => None,
        };
        self.viewed([base, index], (Lent::Viewed, location), span, out)
    }

    /// `get` of a slice the crate reads the address of by a range: the `MutSlice` of where that
    /// lies, or none where indexing by it panics.
    pub(crate) fn viewed_got(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        self.viewed([base, index], (Lent::GotViewed, None), span, out)
    }

    fn viewed(
        &mut self,
        [base, index]: [&'ir Expression; 2],
        (lent, location): (Lent, Option<SwiftExpression>),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // A range of an array is a window of all of it, where it lies.
        if let Type::Reference {
            mutable: false,
            pointee,
        } = &base.ty
            && let Type::Array { element, .. } = &**pointee
        {
            let whole = self.addressed_array(base, &Type::Slice(element.clone()), span, out)?;
            let whole = self.spill(whole, out);
            let before = self.standing.len();
            self.stand(base, whole.clone(), whole);
            let viewed = self.sliced(base, index, lent, location, span, out);
            self.standing.truncate(before);
            return viewed;
        }
        self.kept_operands.push(base);
        let viewed = self.sliced(base, index, lent, location, span, out);
        self.kept_operands.retain(|kept| !std::ptr::eq(*kept, base));
        viewed
    }
}
