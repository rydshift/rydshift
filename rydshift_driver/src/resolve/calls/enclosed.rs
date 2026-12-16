//! `size_of_val`, `align_of_val` and `Layout::for_value` of a value whose type ends in an unsized
//! one inside structs, tuples, cells, locks and buffered streams. rustc's layout of such a type is
//! its prefix alone, so the tail is measured and laid after each prefix around it, as Rust's
//! `size_of_val` lays it.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Ty, TyCtxt, TyKind, TypingEnv, Unnormalized};
use rydshift_ir::call::Call;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal, StdField};
use rydshift_ir::layout::measure::{TailPrefix, TailStep, UnsizedMeasure, UnsizedTail};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::layout::LayoutFunction;
use rydshift_ir::types::{IntType, Type, Tys};

use super::super::body::BodyResolver;
use super::super::expr::aggregate::FieldFailure;
use super::super::paths::std_path;
use super::site::{CallOperands, CallSite};

/// What a measuring call gives of the layout it measures.
#[derive(Clone, Copy)]
pub(super) enum Measured {
    Size,
    Align,
    Layout,
}

impl Measured {
    pub(super) const fn of(item: StdItem) -> Option<Self> {
        let StdItem::Layout(function) = item else {
            return None;
        };
        match function {
            LayoutFunction::SizeOfVal => Some(Self::Size),
            LayoutFunction::AlignOfVal => Some(Self::Align),
            LayoutFunction::ForValue => Some(Self::Layout),
            LayoutFunction::SizeOf
            | LayoutFunction::AlignOf
            | LayoutFunction::OffsetOf
            | LayoutFunction::NeedsDrop
            | LayoutFunction::New
            | LayoutFunction::Array
            | LayoutFunction::Size
            | LayoutFunction::Align
            | LayoutFunction::Enclosing
            | LayoutFunction::FromSizeAlign
            | LayoutFunction::TypeName
            | LayoutFunction::TypeNameOfVal => None,
        }
    }
}

/// A type around the unsized tail, as rustc lays out its prefix.
struct Prefix {
    /// Where its last field starts, before the tail's alignment is applied.
    offset: u64,
    /// Its alignment without the tail.
    align: u64,
    /// The alignment its `repr(packed)` caps the tail's at, 0 where it has none.
    packed: u64,
}

/// How the tail is reached from a value of a type around it: by its last field, of a struct or
/// a tuple, or what a standard type holds, of the type `held`.
enum Step<'tcx> {
    Field { field: usize, held: Ty<'tcx> },
    Std { field: StdField, held: Ty<'tcx> },
}

/// What lies around an unsized tail: each type's prefix, outermost first, how each step from a
/// type reaches inward, and the tail.
pub(in crate::resolve) struct Enclosed<'tcx> {
    prefixes: Vec<Prefix>,
    steps: Vec<(Ty<'tcx>, Step<'tcx>)>,
    tail: Ty<'tcx>,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What lies around the unsized tail of `pointee`, where its type ends in one inside others.
    /// `None` where it is sized, is the tail itself, or is generic past what rustc lays out.
    pub(super) fn enclosed(
        &self,
        pointee: Ty<'tcx>,
    ) -> Result<Option<Enclosed<'tcx>>, &'static str> {
        enclosed_in(self.resolver.tcx, self.typing_env, pointee)
    }
}

/// What lies around the unsized tail of `pointee` in `typing_env`, as `BodyResolver::enclosed`.
pub(in crate::resolve) fn enclosed_in<'tcx>(
    tcx: TyCtxt<'tcx>,
    typing_env: TypingEnv<'tcx>,
    pointee: Ty<'tcx>,
) -> Result<Option<Enclosed<'tcx>>, &'static str> {
    {
        let mut prefixes = Vec::new();
        let mut steps = Vec::new();
        let mut current = pointee;
        // The value a standard type holds, which its own fields stand between.
        let mut within: Option<Ty<'tcx>> = None;
        loop {
            if within == Some(current) {
                within = None;
            }
            let (last, written) = match current.kind() {
                TyKind::Adt(adt, arguments) if adt.is_struct() => {
                    let Some((index, field)) =
                        adt.non_enum_variant().fields.iter_enumerated().last()
                    else {
                        break;
                    };
                    (
                        index.as_usize(),
                        field.ty(tcx, arguments).skip_normalization(),
                    )
                }
                TyKind::Tuple(fields) => {
                    let Some(last) = fields.len().checked_sub(1) else {
                        break;
                    };
                    let Some(field) = fields.get(last) else {
                        break;
                    };
                    (last, *field)
                }
                _ => break,
            };
            let field_ty = tcx
                .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(written))
                .unwrap_or(written);
            if field_ty.is_sized(tcx, self.typing_env) {
                break;
            }
            let step = if within.is_some() {
                None
            } else {
                match current.kind() {
                    TyKind::Adt(adt, arguments) => {
                        match StdType::parse(&std_path(tcx, adt.did())) {
                            None => Some(Step::Field {
                                field: last,
                                held: field_ty,
                            }),
                            Some(std_type) => match held_value(std_type, arguments, field_ty) {
                                Some((field, held)) => Some(Step::Std { field, held }),
                                // A standard type unsized of its own, as a `Path`, is the tail.
                                None => break,
                            },
                        }
                    }
                    _ => Some(Step::Field {
                        field: last,
                        held: field_ty,
                    }),
                }
            };
            let Ok(layout) = tcx.layout_of(
                self.typing_env
                    .as_query_input(tcx.erase_and_anonymize_regions(current)),
            ) else {
                return Ok(None);
            };
            let packed = match current.kind() {
                TyKind::Adt(adt, _) => adt.repr().pack.map_or(0, |pack| pack.bytes()),
                _ => 0,
            };
            prefixes.push(Prefix {
                offset: layout.fields.offset(last).bytes(),
                align: layout.align.abi.bytes(),
                packed,
            });
            if let Some(step) = step {
                if let Step::Std { held, .. } = step
                    && held != field_ty
                {
                    within = Some(held);
                }
                steps.push((current, step));
            }
            current = field_ty;
        }
        if prefixes.is_empty() {
            return Ok(None);
        }
        if within.is_some() {
            return Err("the size of a value whose unsized part a standard type holds otherwise");
        }
        Ok(Some(Enclosed {
            prefixes,
            steps,
            tail: current,
        }))
    }
}

impl<'tcx> Enclosed<'tcx> {
    /// The tail, which the measure reads the unsized part of.
    pub(in crate::resolve) const fn tail(&self) -> Ty<'tcx> {
        self.tail
    }

    /// How generic code measures a value of the type around the tail, whose unsized part is
    /// `tail`: the steps inward, each struct of the program's by the symbol `symbol_of` gives.
    pub(in crate::resolve) fn measure(
        &self,
        tail: UnsizedTail,
        symbol_of: impl Fn(DefId) -> Option<SymbolId>,
    ) -> Option<UnsizedMeasure> {
        let steps = self
            .steps
            .iter()
            .map(|(holder, step)| match step {
                Step::Field { field, .. } => match holder.kind() {
                    TyKind::Adt(adt, _) => Some(TailStep::Field {
                        symbol: symbol_of(adt.did())?,
                        field: *field,
                    }),
                    _ => Some(TailStep::Tuple(*field)),
                },
                Step::Std { field, .. } => Some(TailStep::Std(*field)),
            })
            .collect::<Option<Vec<_>>>()?;
        let prefixes = self
            .prefixes
            .iter()
            .map(|prefix| TailPrefix {
                offset: prefix.offset,
                align: prefix.align,
                packed: prefix.packed,
            })
            .collect();
        Some(UnsizedMeasure {
            steps,
            prefixes,
            tail,
        })
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call of `measured` on the value the one operand refers to: the layout of its tail, laid
    /// after each prefix around it, innermost first.
    pub(super) fn enclosed_layout(
        &mut self,
        measured: Measured,
        enclosed: Enclosed<'tcx>,
        (def_id, generic_args): (DefId, GenericArgsRef<'tcx>),
        site: &CallSite<'tcx>,
        operands: CallOperands<'_>,
    ) -> Result<ExpressionKind, Box<Expression>> {
        let tcx = self.resolver.tcx;
        let span = site.span;
        let at = self.resolver.span(span);
        let mut arguments = self.std_arguments(def_id, generic_args, site, operands);
        let (Some(reference), true) = (arguments.pop(), arguments.is_empty()) else {
            return Err(Box::new(self.unsupported_call(
                site,
                "a measure of a value not handed one reference",
            )));
        };
        let Some(pointee) = generic_args.types().next() else {
            return Err(Box::new(
                self.unsupported_call(site, "a measure of a value of no type"),
            ));
        };
        let mut place = Expression {
            kind: ExpressionKind::Deref(Box::new(reference)),
            ty: self.ty(pointee, span),
            span: at,
        };
        for (holder, step) in enclosed.steps {
            let (kind, held) = match step {
                Step::Field { field, held } => {
                    match self.field_access(holder, place, 0, field, span) {
                        Ok(kind) => (kind, held),
                        Err(FieldFailure::Unsupported(what)) => {
                            return Err(Box::new(self.unsupported_call(site, what)));
                        }
                        Err(FieldFailure::Reported) => {
                            return Err(Box::new(self.unsupported_value(site)));
                        }
                    }
                }
                Step::Std { field, held } => (
                    ExpressionKind::StdField {
                        base: Box::new(place),
                        field,
                    },
                    held,
                ),
            };
            place = Expression {
                kind,
                ty: self.ty(held, span),
                span: at,
            };
        }
        let tail_ref = Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, enclosed.tail);
        let borrowed = Expression {
            kind: ExpressionKind::Borrow {
                mutable: false,
                place: Box::new(place),
            },
            ty: self.ty(tail_ref, span),
            span: at,
        };
        let layout_ty = Type::Std(StdType::Layout, Tys::new(Vec::new()));
        let for_value = StdItem::Layout(LayoutFunction::ForValue);
        let mut layout = Expression {
            kind: ExpressionKind::Call {
                call: Call {
                    layouts: self.std_layouts(
                        for_value,
                        tcx.mk_args(&[enclosed.tail.into()]),
                        span,
                    ),
                    ..Call::std(for_value)
                },
                arguments: vec![borrowed],
            },
            ty: layout_ty.clone(),
            span: at,
        };
        let count = |value: u64| Expression {
            kind: ExpressionKind::Literal(Literal::Int {
                magnitude: u128::from(value),
                negative: false,
            }),
            ty: Type::Int(IntType::Usize),
            span: at,
        };
        for prefix in enclosed.prefixes.iter().rev() {
            layout = Expression {
                kind: ExpressionKind::Call {
                    call: Call::std(StdItem::Layout(LayoutFunction::Enclosing)),
                    arguments: vec![
                        layout,
                        count(prefix.offset),
                        count(prefix.align),
                        count(prefix.packed),
                    ],
                },
                ty: layout_ty.clone(),
                span: at,
            };
        }
        let read = match measured {
            Measured::Layout => return Ok(layout.kind),
            Measured::Size => LayoutFunction::Size,
            Measured::Align => LayoutFunction::Align,
        };
        Ok(ExpressionKind::Call {
            call: Call::std(StdItem::Layout(read)),
            arguments: vec![layout],
        })
    }
}

/// What the standard type `std_type`, at `arguments`, holds its unsized value as, and of what
/// type, its last field being of `field_ty`: none where it is no holder but unsized of its own.
fn held_value<'tcx>(
    std_type: StdType,
    arguments: GenericArgsRef<'tcx>,
    field_ty: Ty<'tcx>,
) -> Option<(StdField, Ty<'tcx>)> {
    let held = arguments.types().next();
    if matches!(
        std_type,
        StdType::Cell | StdType::RefCell | StdType::Mutex | StdType::RwLock
    ) {
        Some((StdField::CellValue, held?))
    } else if matches!(std_type, StdType::ManuallyDrop | StdType::UnsafeCell) {
        Some((StdField::TransparentValue, held?))
    } else if matches!(std_type, StdType::BufReader | StdType::BufWriter) {
        Some((StdField::StreamInner, held?))
    } else if std_type == StdType::LineWriter {
        Some((StdField::StreamInner, field_ty))
    } else {
        None
    }
}
