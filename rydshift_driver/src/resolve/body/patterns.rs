//! Patterns in a body, including the constants they match.

use rustc_ast::ByRef;
use rustc_data_structures::fx::FxHashMap;
use rustc_hir::{Mutability, RangeEnd};
use rustc_middle::thir::{Pat, PatKind, PatRangeBoundary};
use rustc_middle::ty::{Ty, TyKind, Value};
use rustc_span::Span;
use rydshift_ir::constructor::StdConstructor;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::pattern::{
    BindingRead, Pattern, ReferenceMutability, SliceKind, SliceRest, SliceRestView,
};
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::paths::std_path;
use super::BodyResolver;
use super::bindings::{collect_pattern_bindings, replace_pattern_bindings};

impl<'r, 'tcx> BodyResolver<'r, 'tcx> {
    pub fn pattern(&mut self, pattern: &Pat<'tcx>) -> Pattern {
        match &pattern.kind {
            PatKind::Wild | PatKind::Missing => Pattern::Wildcard,
            PatKind::Binding {
                var,
                name,
                mode,
                subpattern: None,
                ty,
                ..
            } => {
                let rust_ty = *ty;
                let ty = self.ty(*ty, pattern.span);
                let local =
                    self.declare(Some(*var), name.as_str(), ty, mode.1.is_mut(), pattern.span);
                Pattern::Binding {
                    local,
                    read: self.binding_read(mode.0, rust_ty, pattern.span),
                }
            }
            PatKind::Binding {
                var,
                name,
                mode,
                subpattern: Some(subpattern),
                ty,
                ..
            } => {
                let rust_ty = *ty;
                let ty = self.ty(*ty, pattern.span);
                let local =
                    self.declare(Some(*var), name.as_str(), ty, mode.1.is_mut(), pattern.span);
                Pattern::BindingAt {
                    local,
                    read: self.binding_read(mode.0, rust_ty, pattern.span),
                    pattern: Box::new(self.pattern(subpattern)),
                }
            }
            PatKind::Leaf { subpatterns } if matches!(pattern.ty.kind(), TyKind::Tuple(_)) => {
                Pattern::Tuple(
                    subpatterns
                        .iter()
                        .map(|field| (field.field.as_usize(), self.pattern(&field.pattern)))
                        .collect(),
                )
            }
            PatKind::Variant {
                adt_def,
                variant_index,
                subpatterns,
                ..
            } => {
                let fields = subpatterns
                    .iter()
                    .map(|field| (field.field.as_usize(), self.pattern(&field.pattern)))
                    .collect();
                if self
                    .resolver
                    .reject_linked_fields(adt_def.did(), pattern.span)
                {
                    Pattern::Wildcard
                } else if self.resolver.is_user(adt_def.did()) {
                    match self.resolver.symbol_of(adt_def.did()) {
                        Some(symbol) => Pattern::Adt {
                            symbol,
                            variant: variant_index.as_usize(),
                            fields,
                            ty: self.ty(pattern.ty, pattern.span),
                        },
                        None => {
                            self.resolver.error(
                                pattern.span,
                                "rydshift: pattern on an unresolved algebraic data type",
                            );
                            Pattern::Wildcard
                        }
                    }
                } else {
                    let variant = adt_def.variant(*variant_index).name.as_str();
                    let constructor = StdType::parse(&std_path(self.resolver.tcx, adt_def.did()))
                        .and_then(|ty| StdConstructor::parse(ty, variant));
                    match constructor {
                        Some(
                            constructor @ (StdConstructor::OptionNone
                            | StdConstructor::OptionSome
                            | StdConstructor::ResultOk
                            | StdConstructor::ResultErr
                            | StdConstructor::Reverse
                            | StdConstructor::Wrapping
                            | StdConstructor::Saturating
                            | StdConstructor::AssertUnwindSafe
                            | StdConstructor::SendError
                            | StdConstructor::ProcessOutput
                            | StdConstructor::OrderingLess
                            | StdConstructor::OrderingEqual
                            | StdConstructor::OrderingGreater
                            | StdConstructor::Alignment(_)
                            | StdConstructor::PhantomData
                            | StdConstructor::FmtError
                            | StdConstructor::Tagged(_)
                            | StdConstructor::EntryOccupied(_)
                            | StdConstructor::EntryVacant(_)
                            | StdConstructor::AtomicOrdering(_)
                            | StdConstructor::MulticastScope(_)
                            | StdConstructor::IoErrorKind(_)
                            | StdConstructor::AssertEq
                            | StdConstructor::AssertNe
                            | StdConstructor::AssertMatch
                            | StdConstructor::RangeFull
                            | StdConstructor::FpCategory(_)
                            | StdConstructor::Delimiter(_)
                            | StdConstructor::Spacing(_)),
                        ) => Pattern::StdAdt {
                            constructor,
                            fields,
                            ty: self.ty(pattern.ty, pattern.span),
                        },
                        None => {
                            self.resolver.error(
                                pattern.span,
                                "rydshift: a resolved standard-library pattern has no constructor",
                            );
                            Pattern::Wildcard
                        }
                    }
                }
            }
            PatKind::Leaf { subpatterns } => {
                let TyKind::Adt(adt, _) = pattern.ty.kind() else {
                    self.resolver
                        .error(pattern.span, "rydshift: this leaf pattern is not supported");
                    return Pattern::Wildcard;
                };
                if self.resolver.reject_linked_fields(adt.did(), pattern.span) {
                    // What the pattern binds is still declared, so nothing that reads it is
                    // reported again.
                    for field in subpatterns.iter() {
                        self.pattern(&field.pattern);
                    }
                    return Pattern::Wildcard;
                }
                match self.resolver.symbol_of(adt.did()) {
                    Some(symbol) => Pattern::Adt {
                        symbol,
                        variant: 0,
                        fields: subpatterns
                            .iter()
                            .map(|field| (field.field.as_usize(), self.pattern(&field.pattern)))
                            .collect(),
                        ty: self.ty(pattern.ty, pattern.span),
                    },
                    None => match StdType::parse(&std_path(self.resolver.tcx, adt.did())).and_then(
                        |ty| StdConstructor::parse(ty, adt.non_enum_variant().name.as_str()),
                    ) {
                        Some(
                            constructor @ (StdConstructor::Reverse
                            | StdConstructor::Wrapping
                            | StdConstructor::Saturating
                            | StdConstructor::AssertUnwindSafe
                            | StdConstructor::SendError
                            | StdConstructor::ProcessOutput
                            | StdConstructor::RangeFull
                            | StdConstructor::PhantomData
                            | StdConstructor::FmtError),
                        ) => Pattern::StdAdt {
                            constructor,
                            fields: subpatterns
                                .iter()
                                .map(|field| (field.field.as_usize(), self.pattern(&field.pattern)))
                                .collect(),
                            ty: self.ty(pattern.ty, pattern.span),
                        },
                        Some(
                            StdConstructor::OptionNone
                            | StdConstructor::OptionSome
                            | StdConstructor::ResultOk
                            | StdConstructor::ResultErr
                            | StdConstructor::OrderingLess
                            | StdConstructor::OrderingEqual
                            | StdConstructor::OrderingGreater
                            | StdConstructor::Alignment(_)
                            | StdConstructor::AssertEq
                            | StdConstructor::AssertNe
                            | StdConstructor::AssertMatch
                            | StdConstructor::Tagged(_)
                            | StdConstructor::EntryOccupied(_)
                            | StdConstructor::EntryVacant(_)
                            | StdConstructor::AtomicOrdering(_)
                            | StdConstructor::MulticastScope(_)
                            | StdConstructor::IoErrorKind(_)
                            | StdConstructor::FpCategory(_)
                            | StdConstructor::Delimiter(_)
                            | StdConstructor::Spacing(_),
                        )
                        | None => {
                            self.resolver.error(
                                pattern.span,
                                "rydshift: pattern on an unresolved algebraic data type",
                            );
                            Pattern::Wildcard
                        }
                    },
                }
            }
            PatKind::Deref { subpattern, .. } => {
                let (mutability, pointee) = match pattern.ty.kind() {
                    TyKind::Ref(_, pointee, Mutability::Not) => {
                        (ReferenceMutability::Shared, *pointee)
                    }
                    TyKind::Ref(_, pointee, Mutability::Mut) => {
                        (ReferenceMutability::Mutable, *pointee)
                    }
                    _ => {
                        self.resolver.error(
                            pattern.span,
                            "rydshift: dereference pattern without a reference",
                        );
                        return Pattern::Wildcard;
                    }
                };
                Pattern::Deref {
                    pattern: Box::new(self.pattern(subpattern)),
                    mutability,
                    pointee: self.ty(pointee, pattern.span),
                }
            }
            PatKind::Constant { value } => match self.constant_pattern(*value, pattern.span) {
                Some(pattern) => pattern,
                None => {
                    self.resolver.error(
                        pattern.span,
                        "rydshift: this constant pattern is not supported",
                    );
                    Pattern::Wildcard
                }
            },
            PatKind::Range(range) => {
                let value = |boundary| match boundary {
                    PatRangeBoundary::Finite(valtree) => self
                        .constant_literal(
                            Value {
                                ty: range.ty,
                                valtree,
                            },
                            pattern.span,
                        )
                        .map(|(literal, _)| literal),
                    PatRangeBoundary::NegInfinity | PatRangeBoundary::PosInfinity => None,
                };
                Pattern::Range {
                    low: value(range.lo),
                    high: value(range.hi),
                    inclusive: range.end == RangeEnd::Included,
                    ty: self.ty(pattern.ty, pattern.span),
                    span: self.resolver.span(pattern.span),
                }
            }
            PatKind::Or { pats } => {
                // An alternative that never matches is left out, unless every one is.
                let matching: Vec<&Pat<'tcx>> = pats
                    .iter()
                    .filter(|alternative| !self.never_matches(alternative))
                    .collect();
                let alternatives = if matching.is_empty() {
                    pats.iter().collect()
                } else {
                    matching
                };
                let mut patterns: Vec<Pattern> = alternatives
                    .into_iter()
                    .map(|pattern| self.pattern(pattern))
                    .collect();
                let mut bindings = FxHashMap::default();
                if let Some(canonical) = patterns.last() {
                    collect_pattern_bindings(canonical, &self.locals, &mut bindings);
                }
                for pattern in &mut patterns {
                    replace_pattern_bindings(pattern, &self.locals, &bindings);
                }
                Pattern::Or {
                    id: self.resolver.alternatives_id(),
                    alternatives: patterns,
                }
            }
            PatKind::Slice {
                prefix,
                slice,
                suffix,
            } => self.slice_pattern(prefix, slice.as_deref(), suffix, SliceKind::Slice),
            PatKind::Array {
                prefix,
                slice,
                suffix,
            } => {
                // An array pattern matches only an array whose length is known.
                let length = match pattern.ty.kind() {
                    TyKind::Array(_, length) => length
                        .try_to_target_usize(self.resolver.tcx)
                        .and_then(|length| usize::try_from(length).ok()),
                    _ => None,
                };
                let Some(length) = length else {
                    self.resolver.error(
                        pattern.span,
                        "rydshift: an array pattern without the length of its array",
                    );
                    return Pattern::Wildcard;
                };
                self.slice_pattern(
                    prefix,
                    slice.as_deref(),
                    suffix,
                    SliceKind::Array { length },
                )
            }
            PatKind::DerefPattern { subpattern, borrow } => {
                self.deref_pattern(pattern, subpattern, *borrow)
            }
            PatKind::Never => Pattern::Never,
            // The pinned rustc lowers a guard-pattern node as irrefutable and does not evaluate
            // its subpattern or condition.
            PatKind::Guard { .. } => Pattern::Wildcard,
            PatKind::Error(_) => Pattern::Wildcard,
        }
    }

    fn slice_pattern(
        &mut self,
        prefix: &[Pat<'tcx>],
        rest: Option<&Pat<'tcx>>,
        suffix: &[Pat<'tcx>],
        kind: SliceKind,
    ) -> Pattern {
        let rest = rest.map(|rest| {
            let view = match mutable_rest_type(rest) {
                Some(ty) => SliceRestView::Mutable(self.ty(ty, rest.span)),
                None => SliceRestView::Shared(self.ty(rest.ty, rest.span)),
            };
            SliceRest {
                pattern: Box::new(self.pattern(rest)),
                view,
                span: self.resolver.span(rest.span),
            }
        });
        Pattern::Slice {
            kind,
            prefix: prefix.iter().map(|pattern| self.pattern(pattern)).collect(),
            rest,
            suffix: suffix.iter().map(|pattern| self.pattern(pattern)).collect(),
        }
    }

    pub(super) fn pattern_for_initializer(
        &mut self,
        pattern: &Pat<'tcx>,
        initializer: Option<&Expression>,
    ) -> Pattern {
        if let (
            PatKind::Binding {
                var,
                name,
                mode,
                subpattern: None,
                ..
            },
            Some(initializer),
        ) = (&pattern.kind, initializer)
            && initializer.ty.contains_trait_object()
        {
            let concrete_ty = if let ExpressionKind::Tuple(fields) = &initializer.kind {
                Type::Tuple(fields.iter().map(|field| field.ty.clone()).collect())
            } else {
                initializer.ty.clone()
            };
            let local = self.declare(
                Some(*var),
                name.as_str(),
                concrete_ty,
                mode.1.is_mut(),
                pattern.span,
            );
            return Pattern::Binding {
                local,
                read: self.binding_read(mode.0, pattern.ty, pattern.span),
            };
        }
        self.pattern(pattern)
    }

    fn constant_pattern(&self, value: Value<'tcx>, span: Span) -> Option<Pattern> {
        let (literal, ty) = self.constant_literal(value, span)?;
        Some(Pattern::Literal {
            value: literal,
            ty,
            span: self.resolver.span(span),
        })
    }

    fn constant_literal(&self, value: Value<'tcx>, span: Span) -> Option<(Literal, Type)> {
        if matches!(value.ty.kind(), TyKind::Str) {
            let referenced = Value {
                ty: Ty::new_imm_ref(
                    self.resolver.tcx,
                    self.resolver.tcx.lifetimes.re_erased,
                    value.ty,
                ),
                valtree: value.valtree,
            };
            let bytes = referenced.try_to_raw_bytes(self.resolver.tcx)?;
            let text = std::str::from_utf8(bytes).ok()?.to_string();
            return Some((Literal::Str(text), Type::Str));
        }
        let scalar = value.try_to_leaf()?;
        let literal = super::super::literals::scalar_literal(scalar, value.ty)?;
        Some((literal, self.ty(value.ty, span)))
    }

    fn binding_read(&self, mode: ByRef, ty: Ty<'tcx>, span: Span) -> BindingRead {
        match mode {
            ByRef::Yes(_, Mutability::Not) => BindingRead::Shared,
            ByRef::Yes(_, Mutability::Mut) => BindingRead::Mutable,
            ByRef::No if self.type_is_copy(ty) => BindingRead::Copy {
                bound_parts: self.copy_bound_parts(ty, span),
                span: self.resolver.span(span),
            },
            ByRef::No => BindingRead::Move,
        }
    }
}

fn mutable_rest_type<'tcx>(rest: &Pat<'tcx>) -> Option<Ty<'tcx>> {
    match &rest.kind {
        PatKind::Binding { mode, ty, .. } if matches!(mode.0, ByRef::Yes(_, Mutability::Mut)) => {
            Some(*ty)
        }
        PatKind::Wild
        | PatKind::Missing
        | PatKind::Binding { .. }
        | PatKind::Variant { .. }
        | PatKind::Leaf { .. }
        | PatKind::Deref { .. }
        | PatKind::Constant { .. }
        | PatKind::Range(_)
        | PatKind::Slice { .. }
        | PatKind::Array { .. }
        | PatKind::Or { .. }
        | PatKind::Never
        | PatKind::DerefPattern { .. }
        | PatKind::Guard { .. }
        | PatKind::Error(_) => None,
    }
}
