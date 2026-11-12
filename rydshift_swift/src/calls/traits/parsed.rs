//! Text parsed as a type by its `FromStr`.

use crate::body::Lowering;
use crate::swift::Expression as SwiftExpression;
use crate::witnesses::calls::handed;
use rydshift_ir::call::Proof;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

impl<'ir> Lowering<'ir, '_> {
    /// `text` parsed as `target` by its `FromStr`, whose impl `proofs` holds first: through its
    /// witness where a bound hands it in or the crate writes it, and as `str::parse` parses a
    /// type of the standard library's otherwise.
    pub(crate) fn parsed_by(
        &self,
        text: SwiftExpression,
        target: Option<&Type>,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if let Some(proof) = proofs.first()
            && handed(proof)
        {
            return Some(
                self.witness(proof, span)?
                    .member("fromStr")
                    .call(vec![text])
                    .tried(),
            );
        }
        self.parsed(text, target, span)
    }
}
