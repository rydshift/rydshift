//! The methods of a `MaybeUninit`: each is a write to the slot, a borrow of the value in it or a
//! read of that value, which Rust's code makes sure is there. The slot is the place of the value
//! (`StdField::MaybeUninitValue`), and nothing drops what one holds.

use rustc_middle::ty::{Ty, TyKind};
use rustc_span::def_id::DefId;
use rydshift_ir::body::{Block, Statement};
use rydshift_ir::call::Call;
use rydshift_ir::coercion::{CoercionKind, Replaced};
use rydshift_ir::expression::{Expression, ExpressionKind, StdField};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::types::Type;

use super::super::body::BodyResolver;
use super::super::paths::std_key;
use super::site::{CallOperands, CallSite};

/// What a method of a `MaybeUninit` does with its slot.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Access {
    /// `write`: the slot holds another value, and gives the borrow of it.
    Written,
    /// `assume_init_ref`, `assume_init_mut`.
    Borrowed { mutable: bool },
    /// `as_ptr`, `as_mut_ptr`.
    Pointed { mutable: bool },
    /// `assume_init`: the slot itself, taken for its value.
    Assumed,
    /// `assume_init_read`: a bitwise copy.
    Read,
    /// `assume_init_drop`.
    Dropped,
}

impl Access {
    fn parse(path: &str) -> Option<Self> {
        Some(
            match path.strip_prefix("core::mem::maybe_uninit::MaybeUninit::")? {
                "write" => Self::Written,
                "assume_init_ref" => Self::Borrowed { mutable: false },
                "assume_init_mut" => Self::Borrowed { mutable: true },
                "as_ptr" => Self::Pointed { mutable: false },
                "as_mut_ptr" => Self::Pointed { mutable: true },
                "assume_init" => Self::Assumed,
                "assume_init_read" => Self::Read,
                "assume_init_drop" => Self::Dropped,
                _ => return None,
            },
        )
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call at `site` of a method of a `MaybeUninit`, or of `zeroed`.
    pub(super) fn uninit_slot<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        callee: DefId,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        let path = std_key(self.resolver.tcx, callee);
        if matches!(
            path.as_str(),
            "core::mem::zeroed" | "core::mem::maybe_uninit::MaybeUninit::zeroed"
        ) {
            return Ok(self.zeroed_value(site));
        }
        let Some(access) = Access::parse(&path) else {
            return Err(operands);
        };
        let Some(held) = site
            .operands
            .first()
            .and_then(|slot| self.uninit_held(slot.peel_refs()))
        else {
            return Err(operands);
        };
        let mut values = self.resolved_operands(operands).into_iter();
        let Some(slot) = values.next() else {
            self.resolver.error(
                site.span,
                "rydshift: a `MaybeUninit` method without its slot",
            );
            return Ok(self.unsupported_value(site));
        };
        Ok(match access {
            Access::Written => {
                let Some(value) = values.next() else {
                    self.resolver.error(
                        site.span,
                        "rydshift: a `MaybeUninit` written without its value",
                    );
                    return Ok(self.unsupported_value(site));
                };
                self.written_slot(site, held, slot, value)
            }
            Access::Borrowed { mutable } => self.borrowed_value(site, held, slot, mutable),
            Access::Pointed { mutable } => {
                let borrowed = self.borrowed_value(site, held, slot, mutable);
                self.made(
                    site,
                    ExpressionKind::Coerce {
                        kind: CoercionKind::ReferencePointer {
                            replaced: Replaced::Kept,
                            within: None,
                        },
                        operand: Box::new(borrowed),
                    },
                )
            }
            Access::Assumed => self.assumed(site, held, slot),
            Access::Read => self.read_slot(site, held, slot),
            Access::Dropped => {
                let value = self.read_slot(site, held, slot);
                self.made(
                    site,
                    ExpressionKind::Call {
                        call: Call::std(StdItem::Mem(MemFunction::Drop)),
                        arguments: vec![value],
                    },
                )
            }
        })
    }

    /// The type a `MaybeUninit`, `slot`, holds.
    fn uninit_held(&self, slot: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let TyKind::Adt(adt, arguments) = slot.kind() else {
            return None;
        };
        (self.resolver.tcx.lang_items().maybe_uninit() == Some(adt.did()))
            .then(|| arguments.types().next())
            .flatten()
    }

    /// `kind` as what the call at `site` gives.
    fn made(&self, site: &CallSite<'tcx>, kind: ExpressionKind) -> Expression {
        Expression {
            kind,
            ty: self.ty(site.output, site.span),
            span: self.resolver.span(site.span),
        }
    }

    /// The place of the slot `slot` borrows.
    fn slot_place(&self, site: &CallSite<'tcx>, slot: Expression) -> Expression {
        let ty = match &slot.ty {
            Type::Reference { pointee, .. } => pointee.as_ref().clone(),
            other => other.clone(),
        };
        Expression {
            kind: ExpressionKind::Deref(Box::new(slot)),
            ty,
            span: self.resolver.span(site.span),
        }
    }

    /// The place of the value of type `held` in the slot `slot` borrows.
    fn value_place(&self, site: &CallSite<'tcx>, held: Ty<'tcx>, slot: Expression) -> Expression {
        Expression {
            kind: ExpressionKind::StdField {
                base: Box::new(self.slot_place(site, slot)),
                field: StdField::MaybeUninitValue,
            },
            ty: self.ty(held, site.span),
            span: self.resolver.span(site.span),
        }
    }

    fn borrowed_value(
        &self,
        site: &CallSite<'tcx>,
        held: Ty<'tcx>,
        slot: Expression,
        mutable: bool,
    ) -> Expression {
        let place = self.value_place(site, held, slot);
        Expression {
            ty: Type::Reference {
                mutable,
                pointee: rydshift_ir::types::Ty::new(place.ty.clone()),
            },
            span: place.span,
            kind: ExpressionKind::Borrow {
                mutable,
                place: Box::new(place),
            },
        }
    }

    /// `slot`, a `MaybeUninit` by value, as the value in it.
    fn assumed(&self, site: &CallSite<'tcx>, held: Ty<'tcx>, slot: Expression) -> Expression {
        Expression {
            kind: ExpressionKind::Call {
                call: Call::std(StdItem::Mem(MemFunction::MaybeUninitAssume)),
                arguments: vec![slot],
            },
            ty: self.ty(held, site.span),
            span: self.resolver.span(site.span),
        }
    }

    /// The value in the slot `slot` borrows, copied where its type is `Copy` and otherwise taken,
    /// as the slot's own is read no more.
    fn read_slot(&self, site: &CallSite<'tcx>, held: Ty<'tcx>, slot: Expression) -> Expression {
        if !self.type_is_copy(held) {
            return self.assumed(site, held, self.slot_place(site, slot));
        }
        let place = self.value_place(site, held, slot);
        Expression {
            ty: place.ty.clone(),
            span: place.span,
            kind: ExpressionKind::Copy {
                operand: Box::new(place),
                bound_parts: self.copy_bound_parts(held, site.span),
            },
        }
    }

    /// `write`: the slot assigned a `MaybeUninit` of the value, which drops nothing of what it
    /// held, and the borrow of the value there.
    fn written_slot(
        &mut self,
        site: &CallSite<'tcx>,
        held: Ty<'tcx>,
        slot: Expression,
        value: Expression,
    ) -> Expression {
        let mut statements = Vec::new();
        let slot = self.bound("slot", slot, site.span, &mut statements);
        let value = self.bound("value", value, site.span, &mut statements);
        let target = self.slot_place(site, slot.clone());
        let span = self.resolver.span(site.span);
        let filled = Expression {
            ty: target.ty.clone(),
            span,
            kind: ExpressionKind::Call {
                call: Call::std(StdItem::Mem(MemFunction::MaybeUninitNew)),
                arguments: vec![value],
            },
        };
        statements.push(Statement::Expression(Expression {
            kind: ExpressionKind::Assign {
                target: Box::new(target),
                value: Box::new(filled),
            },
            ty: Type::Unit,
            span,
        }));
        let borrowed = self.borrowed_value(site, held, slot, true);
        self.made(
            site,
            ExpressionKind::Block(Block {
                statements,
                tail: Some(Box::new(borrowed)),
            }),
        )
    }
}
