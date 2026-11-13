//! The witnesses of `ToUppercase` and `ToLowercase`, which write the `char`s they have left.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of `witnessed` of `ty`, a case mapping of a `char`, `mapping`.
    pub(super) fn case_mapping_witness(
        &self,
        mapping: StdType,
        witnessed: Witnessed,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        match witnessed {
            Witnessed::Format(FmtTrait::Display) => Some(
                runtime_type(Runtime::Char, Vec::new()).member("CaseMappingDisplay", Vec::new()),
            ),
            Witnessed::Format(FmtTrait::Debug) => {
                let name = if matches!(mapping, StdType::CharToLowercase) {
                    "ToLowercaseDebug"
                } else {
                    "ToUppercaseDebug"
                };
                Some(runtime_type(Runtime::Char, Vec::new()).member(name, Vec::new()))
            }
            Witnessed::Clone => self.iterator_clone_witness(ty, proof, span),
            Witnessed::Format(_)
            | Witnessed::Copy
            | Witnessed::PartialEq
            | Witnessed::PartialOrd
            | Witnessed::Ord
            | Witnessed::Hash
            | Witnessed::Hasher => {
                self.error(
                    span,
                    "rydshift: rustc selected a standard witness for a trait the type does not implement",
                );
                None
            }
        }
    }
}
