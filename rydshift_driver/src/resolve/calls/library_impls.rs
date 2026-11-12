//! The trait implementations the standard library's functions of `LibraryFunction` select.

use rustc_middle::ty::GenericArgsRef;
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::library::LibraryFunction;

use super::super::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The impls `function`'s bounds select at a call of it.
    pub(super) fn library_impls(
        &mut self,
        function: LibraryFunction,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        match function {
            // A `Cow` owns by the `ToOwned` of what it borrows.
            LibraryFunction::CowIntoOwned | LibraryFunction::CowToMut => generic_args
                .types()
                .next()
                .map(|borrowed| self.prove(StdTrait::ToOwned, borrowed, &[], span))
                .into_iter()
                .collect(),
            // `Bound::cloned` clones what its bound borrows.
            LibraryFunction::BoundCloned => generic_args
                .types()
                .next()
                .map(|value| self.prove(StdTrait::Clone, value, &[], span))
                .into_iter()
                .collect(),
            // `decode_utf16` makes an iterator of the units it is handed by their `IntoIterator`.
            LibraryFunction::CharDecodeUtf16 => generic_args
                .types()
                .next()
                .map(|units| self.prove(StdTrait::IntoIterator, units, &[], span))
                .into_iter()
                .collect(),
            // These take nothing but their operands, and a record to order a key by.
            // `max_by_key` and `min_by_key` compare the keys by `PartialOrd::lt`.
            function => generic_args
                .types()
                .nth(2)
                .filter(|_| function.orders_by_key())
                .map(|key| self.prove(StdTrait::PartialOrd, key, &[], span))
                .into_iter()
                .collect(),
        }
    }
}
