//! A struct of the crate's crossing a call: made again of each of its fields crossed, as a move
//! of it moves each field.

use rydshift_ir::adt::AdtKind;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{CROSSING, Instantiation, Toward};
use crate::body::Lowering;
use crate::body::adts::built;
use crate::items::field_name;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::substituted;

impl Lowering<'_, '_> {
    /// `value`, of `declared`, a struct of the crate's, as the side `toward` holds it. A type
    /// that keeps its destructor, or an enum, is refused.
    pub(super) fn crossed_struct(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::Adt(symbol, arguments) = declared else {
            self.module.error(
                span,
                "rydshift: a struct crossing generic code that is no struct",
            );
            return None;
        };
        let adt = self.module.context.index.adt(*symbol);
        let fields = adt.and_then(|adt| {
            let fields = adt.fields()?;
            let variant = fields.variants.first()?;
            (matches!(fields.kind, AdtKind::Struct)
                && self.module.kept_destructor_impl(adt).is_none())
            .then_some((adt, variant))
        });
        let Some((adt, variant)) = fields else {
            return self.module.unsupported(Some(span), CROSSING);
        };
        let (_, to) = self.sides(declared, instantiation, toward, span)?;
        let held = self.settle(value, out);
        let mut crossed = Vec::new();
        for (index, field) in variant.fields.iter().enumerate() {
            let part = substituted(&field.ty, &adt.generics.params, arguments);
            let read = held.clone().member(&field_name(field, index));
            let value = self.crossed(read, &part, instantiation, toward, span, out)?;
            // Swift's compiler crashes on a closure that throws `Panic` handed straight to a
            // property of a generic type: it is held in a constant of its type first.
            let (_, ty) = self.sides(&part, instantiation, toward, span)?;
            let name = self.fresh("field");
            out.push(Statement::Let {
                name: name.clone(),
                ty: Some(ty),
                value: Some(value),
            });
            crossed.push((index, SwiftExpression::name(&name)));
        }
        Some(built(AdtKind::Struct, variant, to, crossed, None))
    }
}
