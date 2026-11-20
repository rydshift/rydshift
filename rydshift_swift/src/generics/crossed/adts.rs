//! A struct or an enum of the crate's crossing a call: made again of each of its fields crossed,
//! as a move of it moves each field, an enum's of the variant it is.

use rydshift_ir::adt::{Adt, AdtKind, Fields, Variant};
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{CROSSING, Instantiation, Toward};
use crate::body::Lowering;
use crate::body::adts::built;
use crate::generics::callables::{ErasedOf, erased};
use crate::items::adts::{VARIANT, accessor};
use crate::items::field_name;
use crate::runtime::thrown::panics;
use crate::swift::{
    Expression as SwiftExpression, Function, Literal, Param, Statement, Type as SwiftType,
};
use crate::types::substituted;

impl Lowering<'_, '_> {
    /// `value`, of `declared`, a struct or an enum of the crate's, as the side `toward` holds it.
    /// A type that keeps its destructor is refused.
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
        let shape = adt.and_then(|adt| {
            let fields = adt.fields()?;
            self.module
                .kept_destructor_impl(adt)
                .is_none()
                .then_some((adt, fields))
        });
        let Some((adt, shape)) = shape else {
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
        let made = self.crossed_shape(
            SwiftExpression::name(&parameter),
            (adt, shape, arguments, &to),
            instantiation,
            toward,
            span,
            &mut body,
        );
        let recurs = self
            .struct_crossings
            .pop()
            .is_some_and(|crossing| crossing.recurs);
        let made = made?;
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

    /// `held`, of `adt`'s `shape` at `arguments`, made again as `to` of its fields crossed: a
    /// struct's, or the fields of the variant an enum is, chosen by which it is.
    fn crossed_shape(
        &mut self,
        held: SwiftExpression,
        (adt, shape, arguments, to): (&Adt, &Fields, &[Type], &SwiftType),
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if shape.kind == AdtKind::Struct {
            let variant = shape.variants.first()?;
            let fields = self.crossed_fields(
                held,
                (adt, variant, arguments, AdtKind::Struct),
                instantiation,
                toward,
                span,
                out,
            )?;
            return Some(built(AdtKind::Struct, variant, to.clone(), fields, None));
        }
        let crossed = self.fresh("crossed");
        out.push(Statement::Let {
            name: crossed.clone(),
            ty: Some(to.clone()),
            value: None,
        });
        let mut arms = Vec::new();
        for variant in &shape.variants {
            let mut arm = Vec::new();
            let fields = self.crossed_fields(
                held.clone(),
                (adt, variant, arguments, AdtKind::Enum),
                instantiation,
                toward,
                span,
                &mut arm,
            )?;
            arm.push(Statement::Assign {
                target: SwiftExpression::name(&crossed),
                value: built(AdtKind::Enum, variant, to.clone(), fields, None),
            });
            arms.push(arm);
        }
        let last = arms.pop()?;
        if arms.is_empty() {
            out.extend(last);
        } else {
            out.push(Statement::Switch {
                value: held.member(VARIANT),
                cases: (0_u128..)
                    .zip(arms)
                    .map(|(position, arm)| {
                        (
                            Literal::Integer {
                                magnitude: position,
                                negative: false,
                            },
                            arm,
                        )
                    })
                    .collect(),
                default: last,
            });
        }
        Some(SwiftExpression::name(&crossed))
    }

    /// Each field of `held`, a struct of `adt`'s `variant` at `arguments`, crossed toward
    /// `toward`, by its place among the fields.
    fn crossed_fields(
        &mut self,
        held: SwiftExpression,
        (adt, variant, arguments, kind): (&Adt, &Variant, &[Type], AdtKind),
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
            // An enum's field is read through the accessor of its variant's.
            let member = match kind {
                AdtKind::Struct => field_name(field, index),
                AdtKind::Enum => accessor(variant, index),
            };
            let read = held.clone().member(&member);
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
