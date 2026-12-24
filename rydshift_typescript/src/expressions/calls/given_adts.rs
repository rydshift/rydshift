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

use super::given_sides::Side;
use super::given_walk::{AdtFunction, Leaf, MadeParam, Walk};
use super::given_within::Within;
use crate::TsCodegen;
use crate::js::{Param as JsParam, TypeParam};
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

/// A type parameter a function of a struct or an enum at `depth` is generic at, of `side`, for
/// the type's parameter at `position`.
fn stand_in(symbol: SymbolId, side: Side, depth: usize, position: usize) -> GenericParamId {
    let (name, offset) = match side {
        Side::Kept => ("Kept", 0),
        Side::Plain => ("Plain", 1),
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
            let part = (declared.clone(), actual.clone());
            return self.on_held(value, &part, (proofs, walk), made);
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
        // `<Kept0, Plain0 extends Kept0>`: what it is not handed what makes is the same either
        // side.
        let made: Vec<MadeParam> = params
            .iter()
            .zip(&function.takes)
            .enumerate()
            .map(|(position, (id, taken))| {
                let kept = stand_in(*symbol, Side::Kept, depth, position);
                MadeParam {
                    id: id.clone(),
                    made: taken.then(|| format!("made{depth}_{position}")),
                    plain: if *taken {
                        stand_in(*symbol, Side::Plain, depth, position)
                    } else {
                        kept.clone()
                    },
                    kept,
                }
            })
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
        // `(held: T<Kept0>, made0_given: (part: Kept0) => Plain0, ..): T<Plain0>`, one function
        // each way, which takes what its way does.
        let template = (template.clone(), template);
        let held = |side| self.side_type((&template.0, &template.1), proofs, inner, side);
        let mut type_params = Vec::new();
        let mut typed = vec![JsParam {
            name: "held".to_owned(),
            ty: Some(held(walk.leaf.from())),
            optional: false,
        }];
        for param in &made {
            let named = |id: &GenericParamId| self.compile_type(&Type::Parameter(id.clone()));
            type_params.push(self.stand_in_param(&param.kept, None));
            let Some(making) = &param.made else {
                continue;
            };
            type_params.push(self.stand_in_param(&param.plain, Some(named(&param.kept))));
            let on = |side| {
                named(match side {
                    Side::Kept => &param.kept,
                    Side::Plain => &param.plain,
                })
            };
            for way in &ways {
                let part = JsParam {
                    name: "part".to_owned(),
                    ty: Some(on(way.from())),
                    optional: false,
                };
                let takes = vec![part, self.lending_param()];
                typed.push(JsParam {
                    name: format!("{making}_{}", way.suffix()),
                    ty: Some(self.js.ty_function(takes, on(way.to()))),
                    optional: false,
                });
            }
        }
        typed.push(self.lending_param());
        let remaking =
            self.js
                .constrained_arrow_expr(type_params, typed, Some(held(walk.leaf.to())), body);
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
                let made = [MadeParam {
                    id: param.clone(),
                    made: Some(String::new()),
                    kept: param.clone(),
                    plain: param.clone(),
                }];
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
        let mut types = Vec::new();
        for ((declared, actual), taken) in arguments.iter().zip(&function.takes) {
            types.push(self.side_type((declared, actual), proofs, walk, Side::Kept));
            if *taken {
                types.push(self.side_type((declared, actual), proofs, walk, Side::Plain));
            }
        }
        self.js
            .call_typed(self.js.ident(&function.name), types, operands)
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
        self.sided_arrow(
            ("part", Some(self.lending_param())),
            part,
            (proofs, walk),
            made,
        )
    }

    /// `lending: Array<() => void>`, what a function that lends is handed to lend by.
    pub(super) fn lending_param(&self) -> JsParam<'a> {
        JsParam {
            name: "lending".to_owned(),
            ty: Some(self.lending_type()),
            optional: false,
        }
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
        let whole = (declared.clone(), actual.clone());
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
            let parts = self.rewritten(&whole, (proofs, walk), written);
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
