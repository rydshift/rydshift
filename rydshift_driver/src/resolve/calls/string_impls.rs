//! Trait implementations selected by calls on strings and text.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::GenericArgsRef;
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::string::StringFunction;

use super::super::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What a string function's bounds select: text is indexed by any `SliceIndex<str>`, and
    /// `parse` reads its target by `FromStr`; nothing else is bounded.
    pub(super) fn string_impls(
        &mut self,
        function: StringFunction,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        match function {
            StringFunction::Contains
            | StringFunction::New
            | StringFunction::Deref
            | StringFunction::Trim
            | StringFunction::IsEmpty
            | StringFunction::StartsWith
            | StringFunction::Len
            | StringFunction::Capacity
            | StringFunction::Reserve
            | StringFunction::TryReserve
            | StringFunction::TryReserveExact
            | StringFunction::ReserveExact
            | StringFunction::ShrinkToFit
            | StringFunction::ShrinkTo
            | StringFunction::ToUppercase
            | StringFunction::StripPrefix
            | StringFunction::Push
            | StringFunction::Chars
            | StringFunction::PushStr
            | StringFunction::Insert
            | StringFunction::CharIndices
            | StringFunction::Bytes
            | StringFunction::Find
            | StringFunction::Rfind
            | StringFunction::Split
            | StringFunction::SplitWhitespace
            | StringFunction::Lines
            | StringFunction::TrimStart
            | StringFunction::TrimEnd
            | StringFunction::TrimMatches
            | StringFunction::StripSuffix
            | StringFunction::Replace
            | StringFunction::ToLowercase
            | StringFunction::EndsWith
            | StringFunction::Repeat
            | StringFunction::SplitOnce
            | StringFunction::AsBytes
            | StringFunction::ToAsciiUppercase
            | StringFunction::ToAsciiLowercase
            | StringFunction::MakeAsciiUppercase
            | StringFunction::MakeAsciiLowercase
            | StringFunction::EqIgnoreAsciiCase
            | StringFunction::Truncate
            | StringFunction::Clear
            | StringFunction::InsertStr
            | StringFunction::Retain
            | StringFunction::Remove
            | StringFunction::Pop
            | StringFunction::SplitOff
            | StringFunction::Drain
            | StringFunction::ReplaceRange
            | StringFunction::TrimStartMatches
            | StringFunction::TrimEndMatches => Vec::new(),
            // Text is indexed by any `SliceIndex<str>`, whose impl generic code is handed.
            StringFunction::Get | StringFunction::GetMut | StringFunction::Index => {
                self.call_proofs(def_id, generic_args, span)
            }
            StringFunction::Parse => generic_args
                .types()
                .next()
                .map(|parsed| self.prove(StdTrait::FromStr, parsed, &[], span))
                .into_iter()
                .collect(),
        }
    }
}
