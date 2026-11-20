//! A struct of the crate's crossing a call: made again of each of its fields crossed, as a move
//! of it moves each field.

use rydshift_ir::adt::{Adt, AdtKind, Variant};
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{CROSSING, Instantiation, Toward};
use crate::body::Lowering;
use crate::body::adts::built;
use crate::generics::callables::{ErasedOf, erased};
use crate::items::field_name;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Function, Param, Statement};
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
        let Type::Adt(symbol, arguments, _) = declared else {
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
        // A struct met again inside itself, as a chain holds the rest of the chain, crosses
        // through the local function its outer crossing declares.
        if let Some(recurring) = self
            .struct_crossings
            .iter_mut()
            .find(|crossing| crossing.declared == *declared && crossing.toward == toward)
        {
            recurring.recurs = true;
            return Some(
                SwiftExpression::name(&recurring.function)
                    .call(vec![value])
                    .tried(),
            );
        }
        let (from, to) = self.sides(declared, instantiation, toward, span)?;
        let parameter = self.fresh("crossing");
        let function = self.fresh("crossed");
        self.struct_crossings.push(StructCrossing {
            declared: declared.clone(),
            toward,
            function: function.clone(),
            recurs: false,
        });
        let mut body = Vec::new();
        let fields = self.crossed_fields(
            SwiftExpression::name(&parameter),
            (adt, variant, arguments),
            instantiation,
            toward,
            span,
            &mut body,
        );
        let recurs = self
            .struct_crossings
            .pop()
            .is_some_and(|crossing| crossing.recurs);
        let made = built(AdtKind::Struct, variant, to.clone(), fields?, None);
        if !recurs {
            out.push(Statement::Let {
                name: parameter,
                ty: Some(from),
                value: Some(value),
            });
            out.extend(body);
            return Some(made);
        }
        body.push(Statement::Return(Some(made)));
        out.push(Statement::Local(Function {
            name: function.clone(),
            is_static: false,
            generics: Vec::new(),
            params: vec![Param {
                label: None,
                name: parameter,
                ty: from,
                inout: false,
                escaping: false,
            }],
            throws: Some(panics()),
            output: to,
            requirements: Vec::new(),
            body: Some(body),
        }));
        Some(SwiftExpression::name(&function).call(vec![value]).tried())
    }

    /// Each field of `held`, a struct of `adt`'s `variant` at `arguments`, crossed toward
    /// `toward`, by its place among the fields.
    fn crossed_fields(
        &mut self,
        held: SwiftExpression,
        (adt, variant, arguments): (&Adt, &Variant, &[Type]),
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<(usize, SwiftExpression)>> {
        // A field of a parameter the struct's own declaration erases is held in that erased form
        // on both sides, as the struct was built.
        let own_erased: Vec<GenericParamId> = erased(&adt.generics, ErasedOf::Parent)
            .into_iter()
            .map(|function| function.param)
            .collect();
        let mut crossed = Vec::new();
        for (index, field) in variant.fields.iter().enumerate() {
            let read = held.clone().member(&field_name(field, index));
            if mentions_any(&field.ty, &own_erased) {
                crossed.push((index, read));
                continue;
            }
            let part = substituted(&field.ty, &adt.generics.params, arguments);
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
        Some(crossed)
    }
}

/// A struct being crossed to a side of a generic call, and the local function that crosses it
/// where it is met again inside itself.
pub(crate) struct StructCrossing {
    declared: Type,
    toward: Toward,
    function: String,
    recurs: bool,
}

/// Whether `ty` names any of `params`.
fn mentions_any(ty: &Type, params: &[GenericParamId]) -> bool {
    let found = std::cell::Cell::new(false);
    ty.replaced(&|part| {
        if matches!(part, Type::Parameter(param) if params.contains(param)) {
            found.set(true);
        }
        None
    });
    found.get()
}
