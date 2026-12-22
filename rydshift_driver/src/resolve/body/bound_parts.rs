//! Where each part a pattern binds by reference lies in what the pattern matches, as rustc lays
//! it out or, where the types are generic, as the layouts the item is handed say, which a back end
//! that holds the part by value places the reference by.

use rustc_abi::{FIRST_VARIANT, FieldIdx, VariantIdx};
use rustc_ast::ByRef;
use rustc_middle::thir::{ExprId, FieldPat, Pat, PatKind};
use rustc_middle::ty::{Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::body::{BoundElement, BoundPart, BoundWithin, HandedBorrow};
use rydshift_ir::symbol::LocalId;

use super::BodyResolver;
use crate::resolve::expr::within::Step;

/// What a pattern's part is measured from, with the steps from that to the part.
#[derive(Clone)]
struct Measured<'tcx> {
    root: MeasuredFrom<'tcx>,
    /// Whether the reference the root is reached through is one inside what is matched.
    nested: bool,
    steps: Vec<Step<'tcx>>,
}

/// What a pattern's parts are measured from, of each type.
#[derive(Clone, Copy)]
enum MeasuredFrom<'tcx> {
    /// What the place matched is a part of.
    Matched(Ty<'tcx>),
    /// What the reference matched refers to.
    Referred(Ty<'tcx>),
    /// The element of the slice the reference matched refers to that is `index` from its start, or
    /// `index` back from the last where `from_end`.
    Element {
        element: Ty<'tcx>,
        index: u64,
        from_end: bool,
    },
}

impl<'tcx> Measured<'tcx> {
    fn from(root: MeasuredFrom<'tcx>, nested: bool) -> Self {
        Self {
            root,
            nested,
            steps: Vec::new(),
        }
    }

    /// What `step` leads to.
    fn then(&self, step: Step<'tcx>) -> Self {
        let mut steps = self.steps.clone();
        steps.push(step);
        Self {
            root: self.root,
            nested: self.nested,
            steps,
        }
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Records where the parts `pattern`, which has been resolved, binds by reference of
    /// `matched` lie: in what `matched` is a part of, or in what it refers to where the pattern
    /// goes through that reference.
    pub(in crate::resolve) fn record_bound_parts(&mut self, pattern: &Pat<'tcx>, matched: ExprId) {
        let root = self.steps(matched).map(|(root, steps)| Measured {
            root: MeasuredFrom::Matched(root),
            nested: false,
            steps,
        });
        self.bound_parts_of(pattern, root.as_ref(), true);
    }

    /// The same of `pattern`, which takes a parameter or a loop's item apart: only what it binds
    /// behind a reference lies where that is said.
    pub(super) fn record_taken_parts(&mut self, pattern: &Pat<'tcx>) {
        self.bound_parts_of(pattern, None, false);
    }

    /// The parts `pattern` binds, which matches what lies at `at`, or nowhere that can be said.
    /// `whole` says it matches the value matched itself.
    fn bound_parts_of(&mut self, pattern: &Pat<'tcx>, at: Option<&Measured<'tcx>>, whole: bool) {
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
                    self.record_bound_part(local, measured, pattern.span);
                }
                if let Some(subpattern) = subpattern {
                    self.bound_parts_of(subpattern, at, whole);
                }
            }
            PatKind::Deref { subpattern, .. }
                if let PatKind::Slice {
                    prefix,
                    slice,
                    suffix,
                } = &subpattern.kind
                    && let TyKind::Slice(element) = subpattern.ty.kind() =>
            {
                let element = |index: usize, from_end: bool| {
                    let root = MeasuredFrom::Element {
                        element: *element,
                        index: u64::try_from(index).ok()?,
                        from_end,
                    };
                    Some(Measured::from(root, !whole))
                };
                for (index, part) in prefix.iter().enumerate() {
                    self.bound_parts_of(part, element(index, false).as_ref(), false);
                }
                // The rest is a slice of its own, which lies where no reference to a value does.
                if let Some(rest) = slice {
                    self.bound_parts_of(rest, None, false);
                }
                for (index, part) in suffix.iter().rev().enumerate() {
                    self.bound_parts_of(part, element(index, true).as_ref(), false);
                }
            }
            PatKind::Deref { subpattern, .. } => {
                // The value matched is a reference the back end names before it is matched; one
                // within it, where the pattern reads it.
                let referred = Measured::from(MeasuredFrom::Referred(subpattern.ty), !whole);
                self.bound_parts_of(subpattern, Some(&referred), false);
            }
            PatKind::Leaf { subpatterns } => {
                self.bound_fields(subpatterns, pattern.ty, FIRST_VARIANT, at);
            }
            PatKind::Variant {
                variant_index,
                subpatterns,
                ..
            } => self.bound_fields(subpatterns, pattern.ty, *variant_index, at),
            PatKind::Array {
                prefix,
                slice,
                suffix,
            } => {
                let TyKind::Array(element, length) = pattern.ty.kind() else {
                    return;
                };
                let length = length
                    .try_to_target_usize(self.resolver.tcx)
                    .and_then(|length| usize::try_from(length).ok());
                let element = |index: Option<usize>| {
                    Some(at?.then(Step::Element(*element, u64::try_from(index?).ok()?)))
                };
                for (index, part) in prefix.iter().enumerate() {
                    self.bound_parts_of(part, element(Some(index)).as_ref(), false);
                }
                if let Some(rest) = slice {
                    self.bound_parts_of(rest, element(Some(prefix.len())).as_ref(), false);
                }
                for (index, part) in suffix.iter().rev().enumerate() {
                    let from_start =
                        length.and_then(|length| length.checked_sub(index.checked_add(1)?));
                    self.bound_parts_of(part, element(from_start).as_ref(), false);
                }
            }
            // A slice no reference is gone through to is a box's, which lies in what the box holds.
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

    /// The parts `fields` bind of the variant `variant` of `holder`, which lies at `at`.
    fn bound_fields(
        &mut self,
        fields: &[FieldPat<'tcx>],
        holder: Ty<'tcx>,
        variant: VariantIdx,
        at: Option<&Measured<'tcx>>,
    ) {
        for field in fields {
            let index: FieldIdx = field.field;
            let part = at.map(|at| at.then(Step::Field(holder, variant, index)));
            self.bound_parts_of(&field.pattern, part.as_ref(), false);
        }
    }

    /// Records that the binding of `local` at `span` is of the part at `measured`.
    fn record_bound_part(&mut self, local: LocalId, measured: &Measured<'tcx>, span: Span) {
        let (referred, element, root) = match measured.root {
            MeasuredFrom::Matched(root) => (false, None, root),
            MeasuredFrom::Referred(root) => (true, None, root),
            MeasuredFrom::Element {
                element,
                index,
                from_end,
            } => {
                let align = self.align_of(element);
                let bound = BoundElement {
                    index,
                    from_end,
                    align,
                };
                (true, Some(bound), element)
            }
        };
        let within = if let Some(laid) = self.laid_within(root, &measured.steps) {
            BoundWithin::Laid(laid)
        } else if let Some(within) = self.handed_steps(root, &measured.steps, span) {
            // Alternatives that bind the same part are handed it once.
            let same = self.bound_parts.iter().any(|part| {
                part.local == local
                    && part.referred == referred
                    && part.nested == measured.nested
                    && part.element == element
                    && matches!(part.within, BoundWithin::Handed(at) if self
                        .handed_borrows
                        .iter()
                        .any(|handed| handed.span == at && handed.within.parts == within.parts))
            });
            if same {
                return;
            }
            let at = self.resolver.span(span);
            self.handed_borrows.push(HandedBorrow { span: at, within });
            BoundWithin::Handed(at)
        } else {
            return;
        };
        self.bound_parts.push(BoundPart {
            local,
            referred,
            nested: measured.nested,
            element,
            within,
        });
    }

    /// The alignment of a value of `ty`, as rustc lays it out: `None` where it is generic.
    fn align_of(&self, ty: Ty<'tcx>) -> Option<u64> {
        let tcx = self.resolver.tcx;
        let laid = tcx
            .layout_of(
                self.typing_env
                    .as_query_input(tcx.erase_and_anonymize_regions(ty)),
            )
            .ok()?;
        Some(laid.align.abi.bytes())
    }
}
