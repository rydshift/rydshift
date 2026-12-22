//! Where each part a pattern binds by reference lies in what the pattern matches, as rustc lays
//! it out, which a back end that holds the part by value places the reference by.

use rustc_abi::FIRST_VARIANT;
use rustc_ast::ByRef;
use rustc_middle::thir::{ExprId, Pat, PatKind};
use rustc_middle::ty::layout::LayoutCx;
use rustc_middle::ty::{Ty, TyKind, TypeVisitableExt};
use rydshift_ir::body::{BoundElement, BoundPart};
use rydshift_ir::coercion::PlaceWithin;

use super::BodyResolver;

/// What a pattern's parts are measured from.
#[derive(Clone, Copy)]
struct Measured {
    /// Whether that is what the value matched refers to, rather than the place matched.
    referred: bool,
    element: Option<BoundElement>,
    within: PlaceWithin,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Records where the parts `pattern`, which has been resolved, binds by reference of
    /// `matched` lie: in what `matched` is a part of, or in what it refers to where the pattern
    /// goes through that reference.
    pub(in crate::resolve) fn record_bound_parts(&mut self, pattern: &Pat<'tcx>, matched: ExprId) {
        let root = self.within(matched).map(|within| Measured {
            referred: false,
            element: None,
            within,
        });
        self.bound_parts_of(pattern, root, true);
    }

    /// The parts `pattern` binds, which matches what lies at `at`, or nowhere that can be said.
    /// `whole` says it matches the value matched itself.
    fn bound_parts_of(&mut self, pattern: &Pat<'tcx>, at: Option<Measured>, whole: bool) {
        match &pattern.kind {
            PatKind::Binding {
                var,
                mode,
                subpattern,
                ..
            } => {
                if let (ByRef::Yes(..), Some(measured), Some(local)) =
                    (mode.0, at, self.local(*var))
                {
                    self.bound_parts.push(BoundPart {
                        local,
                        referred: measured.referred,
                        element: measured.element,
                        within: measured.within,
                    });
                }
                if let Some(subpattern) = subpattern {
                    self.bound_parts_of(subpattern, at, whole);
                }
            }
            PatKind::Deref { subpattern, .. }
                if whole
                    && let PatKind::Slice {
                        prefix,
                        slice,
                        suffix,
                    } = &subpattern.kind
                    && let TyKind::Slice(element) = subpattern.ty.kind() =>
            {
                for (index, part) in prefix.iter().enumerate() {
                    self.bound_parts_of(part, self.element_at(*element, index, false), false);
                }
                // The rest is a slice of its own, which lies where no reference to a value does.
                if let Some(rest) = slice {
                    self.bound_parts_of(rest, None, false);
                }
                for (index, part) in suffix.iter().rev().enumerate() {
                    self.bound_parts_of(part, self.element_at(*element, index, true), false);
                }
            }
            PatKind::Deref { subpattern, .. } => {
                // The value matched is a reference the back end names; one within it is not.
                let referred = whole
                    .then(|| self.size_of(subpattern.ty))
                    .flatten()
                    .filter(|_| !subpattern.ty.has_param())
                    .map(|size| Measured {
                        referred: true,
                        element: None,
                        within: PlaceWithin { offset: 0, size },
                    });
                self.bound_parts_of(subpattern, referred, false);
            }
            PatKind::Leaf { subpatterns } => {
                for field in subpatterns {
                    let part = self.part_at(at, pattern.ty, FIRST_VARIANT, field.field.as_usize());
                    self.bound_parts_of(&field.pattern, part, false);
                }
            }
            PatKind::Variant {
                variant_index,
                subpatterns,
                ..
            } => {
                for field in subpatterns {
                    let part = self.part_at(at, pattern.ty, *variant_index, field.field.as_usize());
                    self.bound_parts_of(&field.pattern, part, false);
                }
            }
            PatKind::Array {
                prefix,
                slice,
                suffix,
            } => {
                let row = self.array_row(pattern.ty);
                let element = |index: usize| {
                    let (size, _) = row?;
                    moved(at?, u64::try_from(index).ok()?.checked_mul(size)?)
                };
                for (index, element_pattern) in prefix.iter().enumerate() {
                    self.bound_parts_of(element_pattern, element(index), false);
                }
                if let Some(rest) = slice {
                    self.bound_parts_of(rest, element(prefix.len()), false);
                }
                for (index, element_pattern) in suffix.iter().rev().enumerate() {
                    let from_end = row.and_then(|(_, length)| {
                        usize::try_from(length)
                            .ok()?
                            .checked_sub(index.checked_add(1)?)
                    });
                    self.bound_parts_of(element_pattern, from_end.and_then(element), false);
                }
            }
            // A slice reached through more than the reference matched is one the back end does not
            // name.
            PatKind::Slice {
                prefix,
                slice,
                suffix,
            } => {
                for part in prefix.iter().chain(slice.as_deref()).chain(suffix) {
                    self.bound_parts_of(part, None, false);
                }
            }
            PatKind::Or { pats } => {
                for alternative in pats {
                    self.bound_parts_of(alternative, at, whole);
                }
            }
            PatKind::DerefPattern { subpattern, .. } => {
                self.bound_parts_of(subpattern, None, false);
            }
            PatKind::Wild
            | PatKind::Missing
            | PatKind::Constant { .. }
            | PatKind::Range(_)
            | PatKind::Never
            | PatKind::Guard { .. }
            | PatKind::Error(_) => {}
        }
    }

    /// Where the field `field` of the variant `variant` of `holder`, which lies at `at`, lies.
    fn part_at(
        &self,
        at: Option<Measured>,
        holder: Ty<'tcx>,
        variant: rustc_abi::VariantIdx,
        field: usize,
    ) -> Option<Measured> {
        let at = at?;
        if holder.has_param() {
            return None;
        }
        let tcx = self.resolver.tcx;
        let laid = tcx
            .layout_of(
                self.typing_env
                    .as_query_input(tcx.erase_and_anonymize_regions(holder)),
            )
            .ok()?;
        let cx = LayoutCx::new(tcx, self.typing_env);
        let laid = if holder.is_enum() {
            laid.for_variant(&cx, variant)
        } else {
            laid
        };
        moved(at, laid.fields.offset(field).bytes())
    }

    /// The element `index` of a slice of `element`s, `from_end` counted back from the last.
    fn element_at(&self, element: Ty<'tcx>, index: usize, from_end: bool) -> Option<Measured> {
        if element.has_param() {
            return None;
        }
        let tcx = self.resolver.tcx;
        let laid = tcx
            .layout_of(
                self.typing_env
                    .as_query_input(tcx.erase_and_anonymize_regions(element)),
            )
            .ok()?;
        let size = laid.size.bytes();
        Some(Measured {
            referred: true,
            element: Some(BoundElement {
                index: u64::try_from(index).ok()?,
                from_end,
                size,
                align: laid.align.abi.bytes(),
            }),
            within: PlaceWithin { offset: 0, size },
        })
    }

    /// The size of the elements of the array `array`, and how many it has.
    fn array_row(&self, array: Ty<'tcx>) -> Option<(u64, u64)> {
        let TyKind::Array(element, length) = array.kind() else {
            return None;
        };
        if element.has_param() {
            return None;
        }
        Some((
            self.size_of(*element)?,
            length.try_to_target_usize(self.resolver.tcx)?,
        ))
    }
}

/// `at`, `offset` bytes further.
fn moved(at: Measured, offset: u64) -> Option<Measured> {
    Some(Measured {
        within: PlaceWithin {
            offset: at.within.offset.checked_add(offset)?,
            size: at.within.size,
        },
        ..at
    })
}
