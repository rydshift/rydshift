//! How the codec of a struct or an enum finds the parts of a value, where a mutable reference an
//! island function gives back is (`IslandLentPlaces.swift`): the local `parts` of the codec gives
//! the place of the field at a position, of the variant the value is for an enum.

use rydshift_ir::adt::{AdtKind, Fields, Variant};
use rydshift_ir::island::reaching::gives_placed_values;
use rydshift_ir::item::{Code, Function, Item};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::items::field_name;
use crate::runtime::{IslandType, Runtime};
use crate::swift::{
    Argument, Expression, Function as SwiftFunction, Literal, Param, Statement, Type as SwiftType,
};

const PLACE: &str = "place";
const INDEX: &str = "index";
const RECORD: &str = "record";
const LEFT: &str = "left";

/// The binding of each field of a variant, in order.
fn bound(index: usize) -> String {
    format!("part{index}")
}

fn unmatched() -> Statement {
    Statement::Expression(Runtime::Panics.value().member("unmatched").call(Vec::new()))
}

fn number(index: usize) -> Expression {
    Expression::Literal(Literal::Integer {
        magnitude: u128::try_from(index).unwrap_or(u128::MAX),
        negative: false,
    })
}

impl SwiftCodegen<'_> {
    /// Whether an island function of the crate gives back a reference into what it was lent, a
    /// mutable one or a shared one whose address may be read, which the codecs of what crosses
    /// find the parts of what they write for.
    pub(super) fn answers_in_place(&self) -> bool {
        let answers = |function: &Function| {
            matches!(function.code, Code::Island(_))
                && rydshift_ir::island::shared::holds_mutable_reference(
                    &function.output,
                    &|symbol| self.context.index.adt(symbol).and_then(|adt| adt.fields()),
                )
        };
        let items = || {
            let modules = self.context.krate.modules.iter();
            modules.flat_map(|module| &module.items)
        };
        gives_placed_values(items())
            || items().any(|item| match item {
                Item::Function(function) => answers(function),
                Item::Impl(implementation) => implementation.functions.iter().any(answers),
                Item::Trait(trait_item) => trait_item
                    .methods
                    .iter()
                    .filter_map(|method| method.default.as_ref())
                    .any(answers),
                Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => false,
            })
    }

    /// The local function `name` that gives the place of the field at a position of the value of
    /// `ty`, a struct or an enum of `fields`, which `field_type` types, at `place`.
    pub(super) fn parts_function(
        &self,
        name: &str,
        (fields, ty): (&Fields, &SwiftType),
        field_type: &dyn Fn(&Type) -> Type,
        span: SpanId,
    ) -> Option<Statement> {
        let mut body = Vec::new();
        for (number_of, variant) in fields.variants.iter().enumerate() {
            let mut found = Vec::new();
            for (position, field) in variant.fields.iter().enumerate() {
                let field_ty = field_type(&field.ty);
                let place = self.field_place(
                    (fields.kind, number_of, variant),
                    position,
                    (ty, &self.swift_type(&field_ty, Some(span))?),
                    self.island_codec(&field_ty, span)?,
                )?;
                found.push(Statement::If {
                    condition: Expression::Binary {
                        operator: "==",
                        lhs: Box::new(Expression::name(INDEX)),
                        rhs: Box::new(number(position)),
                    },
                    then: vec![Statement::Return(Some(place))],
                    otherwise: None,
                });
            }
            if found.is_empty() {
                continue;
            }
            match fields.kind {
                AdtKind::Struct => body.extend(found),
                AdtKind::Enum => body.push(Statement::IfCase {
                    case: variant.name.clone(),
                    bindings: variant.fields.iter().map(|_| None).collect(),
                    value: Expression::name(PLACE)
                        .member("held")
                        .call(vec![Expression::Metatype(ty.clone())]),
                    then: found,
                }),
            }
        }
        body.push(Statement::Return(Some(Expression::Literal(Literal::Nil))));
        Some(Statement::Local(SwiftFunction {
            name: name.to_owned(),
            is_static: false,
            generics: Vec::new(),
            params: vec![
                Param {
                    escaping: true,
                    label: None,
                    name: PLACE.to_owned(),
                    ty: Runtime::Island(IslandType::Place).ty(Vec::new()),
                    inout: false,
                },
                Param {
                    escaping: true,
                    label: None,
                    name: INDEX.to_owned(),
                    ty: SwiftType::named("Swift", &["Int"]),
                    inout: false,
                },
            ],
            throws: None,
            output: SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![Runtime::Island(IslandType::Place).ty(Vec::new())],
            },
            requirements: Vec::new(),
            body: Some(body),
        }))
    }

    /// `IslandParts.field(place, codec, get:, set:)` of the field at `position` of `variant`: a
    /// struct's by its name, an enum's by binding the variant's fields and making it again.
    fn field_place(
        &self,
        (kind, number_of, variant): (AdtKind, usize, &Variant),
        position: usize,
        (record, field): (&SwiftType, &SwiftType),
        codec: Expression,
    ) -> Option<Expression> {
        let (get, set) = match kind {
            AdtKind::Struct => {
                let name = variant
                    .fields
                    .get(position)
                    .map(|declared| field_name(declared, position))?;
                let changed = "changed";
                (
                    vec![Statement::Return(Some(
                        Expression::name(RECORD).member(&name),
                    ))],
                    vec![
                        Statement::Var {
                            name: changed.to_owned(),
                            ty: None,
                            value: Some(Expression::name(RECORD)),
                        },
                        Statement::Assign {
                            target: Expression::name(changed).member(&name),
                            value: Expression::name(LEFT),
                        },
                        Statement::Return(Some(Expression::name(changed))),
                    ],
                )
            }
            AdtKind::Enum => {
                // The getter binds the field it gives, and the setter every field but the one it
                // replaces.
                let bindings = |kept: &dyn Fn(usize) -> bool| -> Vec<Option<String>> {
                    (0..variant.fields.len())
                        .map(|index| kept(index).then(|| bound(index)))
                        .collect()
                };
                let made = Expression::TypeName(record.clone())
                    .member(&variant.name)
                    .call_with(
                        variant
                            .fields
                            .iter()
                            .enumerate()
                            .map(|(index, declared)| Argument {
                                label: declared.name.clone(),
                                value: if index == position {
                                    Expression::name(LEFT)
                                } else {
                                    Expression::Name(bound(index))
                                },
                            })
                            .collect(),
                    );
                (
                    vec![
                        Statement::IfCase {
                            case: variant.name.clone(),
                            bindings: bindings(&|index| index == position),
                            value: Expression::name(RECORD),
                            then: vec![Statement::Return(Some(Expression::Name(bound(position))))],
                        },
                        unmatched(),
                    ],
                    vec![
                        Statement::IfCase {
                            case: variant.name.clone(),
                            bindings: bindings(&|index| index != position),
                            value: Expression::name(RECORD),
                            then: vec![Statement::Return(Some(made))],
                        },
                        unmatched(),
                    ],
                )
            }
        };
        Some(
            Runtime::Island(IslandType::Parts)
                .value()
                .member("field")
                .call_with(
                    [
                        Argument {
                            label: None,
                            value: Expression::name(PLACE),
                        },
                        Argument {
                            label: None,
                            value: codec,
                        },
                    ]
                    .into_iter()
                    .chain((number_of > 0).then(|| Argument {
                        label: Some("variant".to_owned()),
                        value: number(number_of),
                    }))
                    .chain([
                        Argument {
                            label: Some("get".to_owned()),
                            value: Expression::Closure {
                                params: vec![(RECORD.to_owned(), record.clone())],
                                throws: None,
                                output: field.clone(),
                                body: get,
                            },
                        },
                        Argument {
                            label: Some("set".to_owned()),
                            value: Expression::Closure {
                                params: vec![
                                    (RECORD.to_owned(), record.clone()),
                                    (LEFT.to_owned(), field.clone()),
                                ],
                                throws: None,
                                output: record.clone(),
                                body: set,
                            },
                        },
                    ])
                    .collect(),
                ),
        )
    }
}
