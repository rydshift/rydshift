//! What a call gives back, or hands, that holds pinned `Cow`s inside a struct or an enum of the
//! crate's: each field that holds one written over in place. A struct or an enum that holds itself,
//! through a box, a vector or a reference, at any arguments, is made by one function, generic at
//! what makes each of its type parameters, as Swift's are (`forwarded/adts`): one met again inside
//! itself calls it with what makes each of its arguments there, however they grow.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, TSType};
use rydshift_ir::adt::{Adt, AdtKind};
use rydshift_ir::call::Proof;
use rydshift_ir::generics::{GenericParamId, GenericParamKind, ParamOwner};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::{Type, Tys};

use super::given_walk::{AdtFunction, Leaf, Walk};
use super::given_within::Within;
use super::handed_reach::reached;
use crate::TsCodegen;
use crate::js::{Param as JsParam, TypeParam};
use crate::runtime::RuntimeValue;
use crate::runtime::javascript::AdtField;

/// The type parameters of `adt`, in order.
fn type_params(adt: &Adt) -> Vec<GenericParamId> {
    adt.generics
        .params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamKind::Type))
        .map(|param| param.id.clone())
        .collect()
}

/// The type of each field of each variant of `adt`, at a type that has it at `arguments`: its type
/// arguments, then the projections its fields name.
pub(super) fn variant_fields(adt: &Adt, arguments: &[Type]) -> Option<Vec<Vec<Type>>> {
    let at = |ty: &Type| adt.field_type(ty, arguments, &[]);
    Some(
        adt.fields()?
            .variants
            .iter()
            .map(|variant| variant.fields.iter().map(|field| at(&field.ty)).collect())
            .collect(),
    )
}

/// What stands for the projection at `position` of those the fields of the struct or enum
/// `symbol` name, inside the function it is made by, which is generic at each.
fn projected(symbol: SymbolId, position: usize) -> GenericParamId {
    GenericParamId {
        // Past any index of the type's own parameters, which it stands beside.
        index: u32::try_from(position)
            .ok()
            .and_then(|position| position.checked_add(u32::MAX / 2))
            .unwrap_or(u32::MAX),
        name: format!("Projected{position}"),
        is_self: false,
        owner: ParamOwner::Item(symbol),
    }
}

/// Which side of a struct's or an enum's function a type parameter it is generic at is of.
#[derive(Clone, Copy)]
enum Side {
    /// What it is handed.
    From,
    /// What it gives.
    To,
}

/// A type parameter a function of a struct or an enum at `depth` is generic at, of `side`, for
/// the type's parameter at `position`.
fn stand_in(symbol: SymbolId, side: Side, depth: usize, position: usize) -> GenericParamId {
    let (name, offset) = match side {
        Side::From => ("From", 0),
        Side::To => ("To", 1),
    };
    // Its index tells the two sides apart where the name falls back to one by position.
    let index = u32::try_from(position)
        .ok()
        .and_then(|position| position.checked_mul(2))
        .and_then(|index| index.checked_add(offset))
        .unwrap_or(u32::MAX);
    GenericParamId {
        index,
        name: format!("{name}{depth}_{position}"),
        is_self: false,
        owner: ParamOwner::Item(symbol),
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The structs and enums the fields of the struct or enum `symbol` name.
    fn adts_named_by(&self, symbol: SymbolId) -> Vec<SymbolId> {
        let named = std::cell::RefCell::new(Vec::new());
        let fields = self.index.adt(symbol).and_then(Adt::fields);
        for variant in fields.iter().flat_map(|shape| shape.variants.iter()) {
            for field in &variant.fields {
                field.ty.replaced(&|part| {
                    if let Type::Adt(other, ..) = part {
                        named.borrow_mut().push(*other);
                    }
                    None
                });
            }
        }
        named.into_inner()
    }

    /// Whether the struct or enum `symbol` is met again inside its own fields, at any arguments.
    fn holds_itself(&self, symbol: SymbolId) -> bool {
        let mut seen = Vec::new();
        let mut pending = self.adts_named_by(symbol);
        while let Some(next) = pending.pop() {
            if next == symbol {
                return true;
            }
            if !seen.contains(&next) {
                seen.push(next);
                pending.extend(self.adts_named_by(next));
            }
        }
        false
    }

    /// `value`, a struct or an enum of the crate's at `actual`, with each field that holds a pinned
    /// `Cow` written over as `walk` makes it, an enum's of the variant it is: by the function in
    /// scope that makes it where one is, and by one of its own where it holds itself.
    pub(super) fn remade_adt(
        &self,
        value: JsExpression<'a>,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> JsExpression<'a> {
        let (Type::Adt(symbol, declared_arguments, consts), Type::Adt(_, actual_arguments, _)) =
            (declared, actual)
        else {
            return value;
        };
        let arguments: Vec<(Type, Type)> = declared_arguments
            .iter()
            .cloned()
            .zip(actual_arguments.iter().cloned())
            .collect();
        if let Some(function) = walk.function(*symbol) {
            return self.called_adt(function, value, &arguments, proofs, walk);
        }
        if !self.holds_itself(*symbol) {
            let made = self.adt_parts((declared, actual), proofs, walk);
            return self.on_held(value, made);
        }
        let Some(adt) = self.index.adt(*symbol) else {
            return value;
        };
        // Its arguments: its type parameters, then the projections its fields name, each an
        // argument of the function's own, as the projection is at each type it is met at.
        let mut params = type_params(adt);
        params.extend((0..adt.projections.len()).map(|position| projected(*symbol, position)));
        let depth = walk.functions.len();
        let name = format!("remade{depth}");
        let at = |ids: &[Type]| Type::Adt(*symbol, Tys::new(ids.to_vec()), consts.clone());
        let own: Vec<Type> = params.iter().cloned().map(Type::Parameter).collect();
        let template = at(&own);
        let ways = Leaf::ways(walk.site);
        let takes = self.takes(*symbol, (&params, &own), &name);
        let mut functions = walk.functions.to_vec();
        let function = AdtFunction {
            symbol: *symbol,
            name: name.clone(),
            takes,
            ways: ways.clone(),
        };
        functions.push(function.clone());
        let made: Vec<(GenericParamId, String)> = params
            .iter()
            .zip(&function.takes)
            .enumerate()
            .filter(|(_, (_, taken))| **taken)
            .map(|(position, (id, _))| (id.clone(), format!("made{depth}_{position}")))
            .collect();
        // It lends by what each call of it hands it, which is the caller's where it is called.
        let inner = Walk {
            params: &made,
            ways: &ways,
            functions: &functions,
            lending: "lending",
            ..walk
        };
        let body = self.adt_parts((&template, &template), proofs, inner);
        // `<From0, To0 extends From0>(held: T<From0>, made0_given: (part: From0) => To0, ..):
        // T<To0>`, one function each way: what it is not handed one of is the same either side.
        let takes = &function.takes;
        let from: Vec<GenericParamId> = (0..params.len())
            .map(|position| stand_in(*symbol, Side::From, depth, position))
            .collect();
        let to: Vec<GenericParamId> = from
            .iter()
            .zip(takes)
            .enumerate()
            .map(|(position, (from, taken))| {
                if *taken {
                    stand_in(*symbol, Side::To, depth, position)
                } else {
                    from.clone()
                }
            })
            .collect();
        let parameters = |ids: &[GenericParamId]| -> Vec<Type> {
            ids.iter().cloned().map(Type::Parameter).collect()
        };
        // A projection is no parameter of the class: it is the projection at the stand-ins.
        let count = adt.type_argument_count();
        let side = |ids: &[GenericParamId], id: &GenericParamId, position: usize| {
            let projected = position.checked_sub(count);
            match projected.and_then(|projected| adt.projections.get(projected)) {
                Some(projection) => projection.with_parameters(&|param| {
                    let named = params.iter().take(count).position(|own| own == param)?;
                    ids.get(named).cloned().map(Type::Parameter)
                }),
                None => Type::Parameter(id.clone()),
            }
        };
        let mut type_params = Vec::new();
        let mut typed = vec![JsParam {
            name: "held".to_owned(),
            ty: Some(self.compile_type(&at(&parameters(&from)))),
            optional: false,
        }];
        let sides = from.iter().zip(&to).zip(takes).enumerate();
        for (position, ((from_id, to_id), taken)) in sides {
            if position < count {
                type_params.push(self.stand_in_param(from_id, None));
            }
            if !*taken {
                continue;
            }
            let (from, to) = (side(&from, from_id, position), side(&to, to_id, position));
            if position < count {
                type_params.push(self.stand_in_param(to_id, Some(self.compile_type(&from))));
            }
            for way in &ways {
                let part = JsParam {
                    name: "part".to_owned(),
                    ty: Some(self.compile_type(&from)),
                    optional: false,
                };
                let lending = JsParam {
                    name: "lending".to_owned(),
                    ty: Some(self.lending_type()),
                    optional: false,
                };
                let made = self
                    .js
                    .ty_function(vec![part, lending], self.compile_type(&to));
                typed.push(JsParam {
                    name: format!("made{depth}_{position}_{}", way.suffix()),
                    ty: Some(made),
                    optional: false,
                });
            }
        }
        typed.push(JsParam {
            name: "lending".to_owned(),
            ty: Some(self.lending_type()),
            optional: false,
        });
        let remaking = self.js.constrained_arrow_expr(
            type_params,
            typed,
            Some(self.compile_type(&at(&parameters(&to)))),
            body,
        );
        let called = self.called_adt(&function, self.js.ident("given"), &arguments, proofs, walk);
        let scope = vec![
            self.js.let_decl(&name, None, Some(remaking), true),
            self.js.ret(Some(called)),
        ];
        let given = JsParam {
            name: "given".to_owned(),
            ty: None,
            optional: false,
        };
        self.js
            .call(self.js.arrow(vec![given], None, scope), [value])
    }

    /// The declaration of the type parameter `id`, bound by `constraint` where given.
    fn stand_in_param(&self, id: &GenericParamId, constraint: Option<TSType<'a>>) -> TypeParam<'a> {
        TypeParam {
            name: self.generic_parameter(id),
            constraint,
            default: None,
        }
    }

    /// Whether the function `name` of the struct or enum `symbol` takes what makes each of its
    /// arguments, `params`, which `own` names: none of one it holds where no conversion is written
    /// of.
    fn takes(
        &self,
        symbol: SymbolId,
        (params, own): (&[GenericParamId], &[Type]),
        name: &str,
    ) -> Vec<bool> {
        let Some(fields) = self
            .index
            .adt(symbol)
            .and_then(|adt| variant_fields(adt, own))
        else {
            return vec![false; params.len()];
        };
        let fields: Vec<Type> = fields.into_iter().flatten().collect();
        params
            .iter()
            .map(|param| {
                let made = [(param.clone(), String::new())];
                let functions = [AdtFunction {
                    symbol,
                    name: name.to_owned(),
                    takes: vec![true; params.len()],
                    ways: vec![Leaf::Given],
                }];
                let walk = Walk {
                    params: &made,
                    ways: &[Leaf::Given],
                    functions: &functions,
                    ..Walk::at(Leaf::Given)
                };
                fields
                    .iter()
                    .all(|field| self.within((field, field), &[], walk) != Within::Unwritten)
            })
            .collect()
    }

    /// `function(value, made..)`: the function of a struct or an enum called on `value` at
    /// `arguments`, with what makes each of those it takes each way it takes them, as `walk` makes
    /// it otherwise.
    fn called_adt(
        &self,
        function: &AdtFunction,
        value: JsExpression<'a>,
        arguments: &[(Type, Type)],
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> JsExpression<'a> {
        let mut operands = vec![value];
        for (argument, _) in arguments
            .iter()
            .zip(&function.takes)
            .filter(|(_, taken)| **taken)
        {
            for way in &function.ways {
                let lent = Walk {
                    lending: "lending",
                    ..walk.with(*way)
                };
                operands.push(self.made_lending(argument, proofs, lent));
            }
        }
        operands.push(self.lending_of(walk));
        self.js.call(self.js.ident(&function.name), operands)
    }

    /// What `walk` lends by, as a function it calls is handed it: a fresh one where it lends by
    /// none, as a walk that lends by none meets no `&mut` it lends.
    pub(super) fn lending_of(&self, walk: Walk<'_>) -> JsExpression<'a> {
        if walk.lending.is_empty() {
            self.given_by("lending", Vec::new())
        } else {
            self.js.ident(walk.lending)
        }
    }

    /// `(part, lending) => made`, which makes `part`, a declared type and the one at a call, as
    /// `walk` makes it, each `&mut` it meets lent by what the function it is handed to lends by.
    fn made_lending(
        &self,
        part: &(Type, Type),
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> JsExpression<'a> {
        let read = self.js.ident("part");
        let made = if self.remakes((&part.0, &part.1), proofs, walk) {
            self.remade_within(read, (&part.0, &part.1), proofs, walk)
        } else {
            read
        };
        let part = JsParam {
            name: "part".to_owned(),
            ty: None,
            optional: false,
        };
        let lending = JsParam {
            name: "lending".to_owned(),
            ty: Some(self.lending_type()),
            optional: false,
        };
        let params = vec![part, lending];
        self.js.arrow_expr(params, made)
    }

    /// `Array<() => void>`, what a call lends by: each restore of a `&mut` it lent (`Cow.lending`).
    fn lending_type(&self) -> TSType<'a> {
        let restore = self.js.ty_function(Vec::new(), self.js.ty_void());
        self.js.ty_ref("Array", vec![restore])
    }

    /// What `held`, a struct or an enum of the crate's at `actual`, is made: `held` with each field
    /// that holds a pinned `Cow` written over, an enum's of the variant it is.
    fn adt_parts(
        &self,
        (declared, actual): (&Type, &Type),
        proofs: &[Proof],
        walk: Walk<'_>,
    ) -> JsExpression<'a> {
        let held = self.js.ident("held");
        let (Type::Adt(symbol, declared_arguments, _), Type::Adt(_, actual_arguments, _)) =
            (declared, actual)
        else {
            return held;
        };
        let symbol = *symbol;
        let Some(adt) = self.index.adt(symbol) else {
            return held;
        };
        let Some(shape) = adt.fields() else {
            return held;
        };
        let (Some(declared_fields), Some(actual_fields)) = (
            variant_fields(adt, declared_arguments),
            variant_fields(adt, actual_arguments),
        ) else {
            return held;
        };
        let mut made = held;
        for (variant_index, ((variant, declared), actual)) in shape
            .variants
            .iter()
            .zip(&declared_fields)
            .zip(&actual_fields)
            .enumerate()
            .rev()
        {
            let written = declared
                .iter()
                .zip(actual)
                .enumerate()
                .filter(|(_, (declared, actual))| self.remakes((*declared, *actual), proofs, walk))
                .filter_map(|(field_index, (declared, actual))| {
                    let key = self
                        .naming
                        .fields
                        .get(&(symbol, variant_index, field_index))?;
                    let read = self.js.member(self.js.ident("held"), key);
                    let remade = self.remade_within(read, (declared, actual), proofs, walk);
                    Some((key.clone(), remade))
                })
                .collect::<Vec<_>>();
            if written.is_empty() {
                continue;
            }
            let parts = self.js.call(
                self.runtime_member(RuntimeValue::Cow, reached("givenParts", walk)),
                [self.js.ident("held"), self.js.object(written)],
            );
            made = match shape.kind {
                AdtKind::Struct => parts,
                // Each test narrows `held` to its variant, and the rest to the others.
                AdtKind::Enum => {
                    let test = self.js.binary(
                        self.js
                            .member(self.js.ident("held"), AdtField::Tag.as_str()),
                        BinaryOperator::StrictEquality,
                        self.js.string(&variant.name),
                    );
                    self.js.conditional(test, parts, made)
                }
            };
        }
        made
    }
}
