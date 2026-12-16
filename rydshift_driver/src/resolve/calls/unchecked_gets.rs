//! `get_unchecked` and `get_unchecked_mut` of a slice, and `get_unchecked` of a `str`. Each is
//! defined only where what it is indexed by is in the slice, and for a `str` on its character
//! boundaries, and of such an index it gives what `get` and `get_mut` hold in their `Some`, so it
//! is that call unwrapped on the author's word, as `unwrap_unchecked` is.

use rustc_middle::ty::GenericArgsRef;
use rustc_span::def_id::DefId;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::types::{Type, Tys};

use super::super::body::BodyResolver;
use super::super::paths::std_key;
use super::site::{CallOperands, CallSite};

/// The key of each unchecked access, with the access it is on the author's word.
const UNCHECKED: [(&str, StdItem); 4] = [
    (
        "core::slice::slice::get_unchecked",
        StdItem::Slice(SliceFunction::Get),
    ),
    (
        "core::slice::slice::get_unchecked_mut",
        StdItem::Slice(SliceFunction::GetMut),
    ),
    (
        "core::str::str::get_unchecked",
        StdItem::String(StringFunction::Get),
    ),
    (
        "core::str::str::get_unchecked_mut",
        StdItem::String(StringFunction::GetMut),
    ),
];

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call at `site` of `callee`, where `callee` is an unchecked access of a slice or a
    /// `str`: the checked access, unwrapped unchecked.
    pub(super) fn unchecked_get<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        callee: DefId,
        generic_args: GenericArgsRef<'tcx>,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        let key = std_key(self.resolver.tcx, callee);
        let Some(item) = UNCHECKED
            .iter()
            .find_map(|(unchecked, item)| (*unchecked == key).then_some(*item))
        else {
            return Err(operands);
        };
        let span = self.resolver.span(site.span);
        let reached = self.ty(site.output, site.span);
        let checked = Expression {
            kind: ExpressionKind::Call {
                call: Call {
                    item: CallItem::Std(item),
                    proofs: self.std_impls(item, callee, generic_args, site),
                    layouts: self
                        .std_layouts(item, generic_args, site.span)
                        .or_else(|| self.requirement_site(callee, generic_args, site.span)),
                    ..Call::std(item)
                },
                arguments: self.std_arguments(callee, generic_args, site, operands),
            },
            ty: Type::Std(StdType::Option, Tys::new(vec![reached.clone()])),
            span,
        };
        // `unwrap_unchecked` tracks its caller, which is the unchecked access's.
        let caller = self.caller(site.fn_span);
        Ok(Expression {
            kind: ExpressionKind::Call {
                call: Call {
                    caller: Some(caller),
                    site: Some(caller),
                    ..Call::std(StdItem::Library(LibraryFunction::OptionUnwrapUnchecked))
                },
                arguments: vec![checked],
            },
            ty: reached,
            span,
        })
    }
}
