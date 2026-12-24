//! What a call hands generic code that holds values of the callee's type parameters inside another
//! type, behind a `&mut`, in a slice, in a cell, an option or a struct of the crate's, where an
//! impl of the crate's for every `Cow` pins one of them: generic code holds each such `Cow` as that
//! impl's witness does, so the argument is recast whole to that form, a borrow the caller holds by
//! value placed where it lies as the caller's code places it. What sits behind a reference crosses
//! as a place both sides reach, whose every write generic code makes is made back the caller's.

use std::cell::Cell;

use rydshift_ir::call::Proof;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::given_within::parameters_at;
use super::kept_cows::cow_parts;
use crate::body::Lowering;
use crate::items::recast::Crossing;
use crate::items::traits::erased_associated::forwarded::adts::local::{Laying, recast_handed};
use crate::swift::{Expression as SwiftExpression, Type as SwiftType};
use crate::types::parameter;

/// Whether `ty` holds a reference anywhere, behind which generic code reaches the caller's place.
fn behind_reference(ty: &Type) -> bool {
    let holds = Cell::new(false);
    ty.replaced(&|part| {
        if matches!(part, Type::Reference { .. }) {
            holds.set(true);
        }
        None
    });
    holds.get()
}

impl Lowering<'_, '_> {
    /// `value`, of `actual`, handed at `site` to what declares it `declared`, which holds values
    /// of its type parameters inside another type, each at a `Cow` whose bound one of `proofs`
    /// proves by an impl of the crate's for every `Cow`: recast as generic code holds it.
    pub(super) fn handed_within_cows(
        &self,
        value: SwiftExpression,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
        site: (SpanId, usize),
    ) -> SwiftExpression {
        let (span, _) = site;
        let own_value = match declared {
            Type::Reference {
                mutable: false,
                pointee,
            } => pointee.as_ref(),
            other => other,
        };
        // A value of the parameter itself, or a shared reference to one, is `witnessed_cows_at`'s.
        if matches!(own_value, Type::Parameter(_)) {
            return value;
        }
        let mut found = Vec::new();
        parameters_at((declared, actual), &mut found);
        let mut pinned: Vec<(String, SwiftType)> = Vec::new();
        let mut laid: Vec<(SwiftType, Laying)> = Vec::new();
        for (generic, instantiated) in &found {
            let Type::Parameter(id) = generic else {
                continue;
            };
            let name = parameter(id);
            let witnessed = self
                .witnessed_cow_param(proofs, (*generic, *instantiated))
                .zip(cow_parts(instantiated));
            let Some((param, parts)) = witnessed else {
                continue;
            };
            if pinned.iter().any(|(known, _)| *known == name) {
                continue;
            }
            let Some(form) = self.witnessed_cow_form(&param, parts, span) else {
                return value;
            };
            pinned.push((name, form));
            let (borrowed, _) = parts;
            if self.keeps_cow_param(&param)
                && let Some(laying) = self.laying(borrowed, site)
            {
                laid.push(laying);
            }
        }
        if pinned.is_empty() {
            return value;
        }
        // Every other parameter is what the call has it at.
        let at_call = declared.with_parameters(&|id| {
            let name = parameter(id);
            if pinned.iter().any(|(known, _)| *known == name) {
                return None;
            }
            found.iter().find_map(|(generic, instantiated)| {
                matches!(generic, Type::Parameter(other) if other == id)
                    .then(|| (*instantiated).clone())
            })
        });
        let (Some(held), Some(own)) = (self.ty(&at_call, span), self.ty(actual, span)) else {
            return value;
        };
        let held = held.substituted(&pinned);
        if held == own {
            return value;
        }
        let crossing = if behind_reference(declared) {
            Crossing::Placed
        } else {
            Crossing::Moved
        };
        let made = recast_handed(
            self.module,
            span,
            value.clone(),
            (&own, &held),
            (crossing, laid),
        );
        made.unwrap_or_else(|| {
            self.module.error(
                span,
                "rydshift: a `Cow` of a type parameter whose place generic code keeps, of a borrow no conversion is written of",
            );
            value
        })
    }

    /// How the caller's borrow of `borrowed`, held by value, is placed for generic code that keeps
    /// where it lies, keyed by how the caller holds it: a slice in the rows the driver gives for
    /// the operand at `site`, and text where its storage says.
    fn laying(&self, borrowed: &Type, site: (SpanId, usize)) -> Option<(SwiftType, Laying)> {
        let (span, _) = site;
        if self.module.addressed_slice(borrowed) {
            let window = self.ty(
                &Type::Reference {
                    mutable: false,
                    pointee: Ty::new(borrowed.clone()),
                },
                span,
            )?;
            let row = self.nested_operand_row(site, borrowed)?;
            return Some((window, Laying::Row(row)));
        }
        if *borrowed == Type::Str {
            return Some((self.ty(borrowed, span)?, Laying::Text));
        }
        None
    }
}
