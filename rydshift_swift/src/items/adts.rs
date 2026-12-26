//! Structs and enums: a struct is a Swift struct of its fields, an enum a Swift enum whose
//! cases hold each variant's fields. An enum has, beside its cases, which variant a value is
//! (`_variant`) and each field of each variant, to read and to write (`_Variant_field`), which
//! what is generated from the IR reaches its values through. A value whose `Drop` impl is handed
//! witnesses keeps the destructor made where it was built: a struct's last field, and an enum's
//! after each case's fields, which `_destructor` reads. A value that stays in an island is a
//! struct of its handle.

use rydshift_ir::adt::{Adt, AdtKind, Field, Opaque, Pointer, Representation, Variant};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::IntType;

use crate::SwiftCodegen;
use crate::drops::KEPT_DESTRUCTOR;
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::type_params;
use crate::island::header::c_function;
use crate::island::wire::HANDLE;
use crate::items::projected::projected_parameters;
use crate::items::recursive::{apart, apart_name, stored_apart};
use crate::runtime::{IslandType, Runtime};
use crate::swift::{
    Argument, Case, Declaration, Expression, Literal, Param, Requirement, Statement,
    Type as SwiftType,
};
use crate::types::{integer, parameter};

/// The Swift name of the field `index` of a variant: its Rust name, or its position.
pub(crate) fn field_name(field: &Field, index: usize) -> String {
    field.name.clone().unwrap_or_else(|| format!("_{index}"))
}

/// The property of an enum that says which variant a value is.
pub(crate) const VARIANT: &str = "_variant";

/// The property of an enum that gives a value's discriminant, as `discriminant_value` reads it.
pub(crate) const DISCRIMINANT: &str = "_discriminant";

/// The property of an enum that reads and writes the field `index` of `variant`.
pub(crate) fn accessor(variant: &Variant, index: usize) -> String {
    let field = variant
        .fields
        .get(index)
        .map_or_else(|| format!("_{index}"), |field| field_name(field, index));
    format!("_{}_{}", variant.name, field.trim_start_matches('_'))
}

/// `case .name(field: value, ...)`: a value of a variant, each field labelled as its case is, and
/// the destructor it keeps after them, where `values` holds one.
fn case_value(variant: &Variant, values: Vec<Expression>) -> Expression {
    if values.is_empty() {
        return Expression::Implicit(variant.name.clone());
    }
    let labels = variant
        .fields
        .iter()
        .map(|field| field.name.clone())
        .chain(std::iter::once(Some(KEPT_DESTRUCTOR.to_owned())));
    Expression::Call {
        callee: Box::new(Expression::Implicit(variant.name.clone())),
        arguments: labels
            .zip(values)
            .map(|(label, value)| Argument { label, value })
            .collect(),
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// A struct or an enum of the module, generic at each projection it holds.
    pub(crate) fn adt(&self, adt: &'ir Adt) -> Option<Declaration> {
        let outer = self.erased.replace(erased(&adt.generics, ErasedOf::Parent));
        let declared = self.holding_projections(&adt.projections, || self.adt_declaration(adt));
        self.erased.replace(outer);
        declared
    }

    fn adt_declaration(&self, adt: &'ir Adt) -> Option<Declaration> {
        let span = self.symbol_span(adt.symbol);
        // A value carries nothing of a const parameter: the type's functions are handed it.
        let generics: Vec<String> = type_params(&adt.generics)
            .filter(|param| !self.is_erased(&param.id))
            .map(|param| parameter(&param.id))
            .chain(projected_parameters(adt))
            .collect();
        let mut requirements = Vec::new();
        for (name, projection) in projected_parameters(adt).zip(&adt.projections) {
            requirements.extend(self.content_requirement(&name, projection, span)?);
        }
        if let Some(place) = span {
            for bound in &adt.generics.bounds {
                requirements.extend(self.atomic_requirements(bound, place)?);
            }
        }
        let Some(name) = self.context.index.item_name(self.context.krate, adt.symbol) else {
            self.error_unplaced("rydshift: a type the symbol table does not name");
            return None;
        };
        let mut declaration = match &adt.representation {
            Representation::Opaque(Opaque {
                drop: Some(release),
                copy: Some(_),
                ..
            }) => self.kept(name, generics, requirements, release)?,
            Representation::Opaque(opaque) => held(name, generics, requirements, opaque.pointer),
            Representation::Fields(fields) => match fields.kind {
                AdtKind::Struct => {
                    let Some(variant) = fields.variants.first() else {
                        self.error_at(span, "rydshift: a struct with no variant");
                        return None;
                    };
                    self.structure(adt, name, generics, requirements, variant, span)?
                }
                AdtKind::Enum => {
                    let kept = match (self.kept_destructor_impl(adt), span) {
                        (Some(_), Some(place)) => Some(self.kept_destructor_type(adt, place)?),
                        (Some(_) | None, _) => None,
                    };
                    let shape = EnumShape {
                        symbol: adt.symbol,
                        discriminant: fields.discriminant,
                        variants: &fields.variants,
                        kept,
                    };
                    self.enumeration(name, generics, requirements, shape, span)?
                }
            },
        };
        // A type with drop glue has a `_drop` that runs it, and one whose values cross to the
        // crate's island as bytes a codec.
        if let Some(place) = span
            && let Declaration::Struct { members, .. } | Declaration::Enum { members, .. } =
                &mut declaration
        {
            members.extend(
                self.type_drop(adt, place)?
                    .map(|drop| self.isolated_drop(adt.symbol, drop)),
            );
            members.extend(self.island_codec_member(adt, place)?);
        }
        Some(declaration)
    }

    /// A struct of the fields of `variant`, and the destructor a value keeps where its `Drop` impl
    /// is handed witnesses, which its initializer takes last.
    fn structure(
        &self,
        adt: &'ir Adt,
        name: String,
        generics: Vec<String>,
        requirements: Vec<Requirement>,
        variant: &'ir Variant,
        span: Option<rydshift_ir::symbol::SpanId>,
    ) -> Option<Declaration> {
        let mut members = Vec::new();
        let mut params = Vec::new();
        let mut body = Vec::new();
        for (index, field) in variant.fields.iter().enumerate() {
            let field_name = field_name(field, index);
            let ty = self.swift_type(&field.ty, span)?;
            // The field of what the struct holds of its own type is stored behind an object.
            let (stored, value) = if self.holds_itself(adt.symbol, &field.ty) {
                let stored = apart_name(&field_name);
                members.extend(stored_apart(&field_name, &ty));
                (stored, apart(Expression::name(&field_name)))
            } else {
                members.push(Declaration::Stored {
                    name: field_name.clone(),
                    ty: ty.clone(),
                });
                (field_name.clone(), Expression::name(&field_name))
            };
            params.push(Param {
                escaping: true,
                label: field.name.clone(),
                name: field_name,
                ty,
                inout: false,
            });
            body.push(Statement::Assign {
                target: Expression::SelfValue.member(&stored),
                value,
            });
        }
        if self.kept_destructor_impl(adt).is_some()
            && let Some(place) = span
        {
            let ty = self.kept_destructor_type(adt, place)?;
            members.push(Declaration::Stored {
                name: KEPT_DESTRUCTOR.to_owned(),
                ty: ty.clone(),
            });
            params.push(Param {
                escaping: true,
                label: Some(KEPT_DESTRUCTOR.to_owned()),
                name: KEPT_DESTRUCTOR.to_owned(),
                ty,
                inout: false,
            });
            body.push(Statement::Assign {
                target: Expression::SelfValue.member(KEPT_DESTRUCTOR),
                value: Expression::name(KEPT_DESTRUCTOR),
            });
        }
        members.push(Declaration::Initializer { params, body });
        Some(Declaration::Struct {
            name,
            generics,
            conforms: Vec::new(),
            requirements,
            members,
        })
    }

    /// An enum of `shape`'s variants: a case of each, and what reads which a value is and each
    /// field of it, and the destructor it keeps, where it keeps one.
    fn enumeration(
        &self,
        name: String,
        generics: Vec<String>,
        requirements: Vec<Requirement>,
        shape: EnumShape<'ir>,
        span: Option<rydshift_ir::symbol::SpanId>,
    ) -> Option<Declaration> {
        let EnumShape {
            symbol,
            discriminant,
            variants,
            kept,
        } = shape;
        let mut cases = Vec::new();
        let mut members = Vec::new();
        let mut which = Vec::new();
        let mut discriminants = Vec::new();
        let mut destructors = Vec::new();
        for (position, variant) in variants.iter().enumerate() {
            let mut fields = Vec::new();
            let held = variant
                .fields
                .len()
                .saturating_add(usize::from(kept.is_some()));
            for (index, field) in variant.fields.iter().enumerate() {
                let ty = self.swift_type(&field.ty, span)?;
                fields.push((field.name.clone(), ty.clone()));
                members.push(field_accessor(variant, index, ty, held));
            }
            // Each case holds the destructor its value keeps, after its fields.
            if let Some(kept) = &kept {
                fields.push((Some(KEPT_DESTRUCTOR.to_owned()), kept.clone()));
                let mut bindings: Vec<Option<String>> = vec![None; variant.fields.len()];
                bindings.push(Some("destructor".to_owned()));
                destructors.push(Statement::IfCase {
                    case: variant.name.clone(),
                    bindings,
                    value: Expression::SelfValue,
                    then: vec![Statement::Return(Some(Expression::name("destructor")))],
                });
            }
            cases.push(Case {
                name: variant.name.clone(),
                fields,
                indirect: variant
                    .fields
                    .iter()
                    .any(|field| self.holds_itself(symbol, &field.ty)),
            });
            which.push(Statement::IfCase {
                case: variant.name.clone(),
                bindings: Vec::new(),
                value: Expression::SelfValue,
                then: vec![Statement::Return(Some(Expression::index(position)))],
            });
            discriminants.push(Statement::IfCase {
                case: variant.name.clone(),
                bindings: Vec::new(),
                value: Expression::SelfValue,
                then: vec![Statement::Return(Some(Expression::Typed {
                    literal: Literal::Integer {
                        magnitude: variant.discriminant.magnitude,
                        negative: variant.discriminant.negative,
                    },
                    ty: integer(discriminant),
                }))],
            });
        }
        which.push(unmatched());
        discriminants.push(unmatched());
        if let Some(kept) = kept {
            destructors.push(unmatched());
            members.push(Declaration::Computed {
                name: KEPT_DESTRUCTOR.to_owned(),
                ty: kept,
                get: destructors,
                set: None,
            });
        }
        members.insert(
            0,
            Declaration::Computed {
                name: DISCRIMINANT.to_owned(),
                ty: integer(discriminant),
                get: discriminants,
                set: None,
            },
        );
        members.insert(
            0,
            Declaration::Computed {
                name: VARIANT.to_owned(),
                ty: SwiftType::named("Swift", &["Int"]),
                get: which,
                set: None,
            },
        );
        Some(Declaration::Enum {
            name,
            generics,
            requirements,
            cases,
            members,
        })
    }
}

impl SwiftCodegen<'_> {
    /// A `Copy` type whose values stay in an island: a struct of what frees each when nothing
    /// reaches it, through the island's export `release`, read as the handle it holds.
    fn kept(
        &self,
        name: String,
        generics: Vec<String>,
        requirements: Vec<Requirement>,
        release: &str,
    ) -> Option<Declaration> {
        self.import_island()?;
        let handle = Runtime::Island(IslandType::Handle).ty(Vec::new());
        let kept = Runtime::Island(IslandType::Kept).ty(Vec::new());
        Some(Declaration::Struct {
            name,
            generics,
            conforms: vec![Runtime::Island(IslandType::Placed).ty(Vec::new())],
            requirements,
            members: vec![
                Declaration::Stored {
                    name: KEPT.to_owned(),
                    ty: kept,
                },
                Declaration::Computed {
                    name: HANDLE.to_owned(),
                    ty: handle.clone(),
                    get: vec![Statement::Return(Some(
                        Expression::SelfValue.member(KEPT).member(KEPT_HANDLE),
                    ))],
                    set: None,
                },
                Declaration::Initializer {
                    params: vec![Param {
                        escaping: true,
                        label: Some(HANDLE.to_owned()),
                        name: HANDLE.to_owned(),
                        ty: handle,
                        inout: false,
                    }],
                    body: vec![Statement::Assign {
                        target: Expression::SelfValue.member(KEPT),
                        value: Runtime::Island(IslandType::Kept).value().call(vec![
                            self.island_entries(),
                            Expression::name(HANDLE),
                            Expression::Name(c_function(release)),
                        ]),
                    }],
                },
            ],
        })
    }
}

/// What holds a value of a `Copy` type that stays in an island.
const KEPT: &str = "kept";

/// What a value of the opaque type `opaque`, `value`, hands a call that reads it in the island:
/// what holds it where it is of a `Copy` type, which the call holds until the island has read
/// it, and otherwise its handle.
pub(crate) fn held_for_call(opaque: &Opaque, value: Expression) -> Expression {
    match opaque {
        Opaque {
            drop: Some(_),
            copy: Some(_),
            ..
        } => value.member(KEPT),
        Opaque { .. } => value.member(HANDLE),
    }
}

/// The handle an `IslandKept` holds.
const KEPT_HANDLE: &str = "handle";

/// A type whose values stay in an island: a struct of the handle generated code holds each by,
/// which holds a pointer's metadata where only that knows a value's size.
fn held(
    name: String,
    generics: Vec<String>,
    requirements: Vec<Requirement>,
    pointer: Pointer,
) -> Declaration {
    let ty = Runtime::Island(handle_type(pointer)).ty(Vec::new());
    Declaration::Struct {
        name,
        generics,
        conforms: vec![Runtime::Island(IslandType::Placed).ty(Vec::new())],
        requirements,
        members: vec![
            Declaration::Stored {
                name: HANDLE.to_owned(),
                ty: ty.clone(),
            },
            Declaration::Initializer {
                params: vec![Param {
                    escaping: true,
                    label: Some(HANDLE.to_owned()),
                    name: HANDLE.to_owned(),
                    ty,
                    inout: false,
                }],
                body: vec![Statement::Assign {
                    target: Expression::SelfValue.member(HANDLE),
                    value: Expression::name(HANDLE),
                }],
            },
        ],
    }
}

/// What an enum is made of: its variants, the type of its discriminant, and the type of the
/// destructor each value keeps, where its `Drop` impl is handed witnesses.
struct EnumShape<'ir> {
    symbol: SymbolId,
    discriminant: IntType,
    variants: &'ir [Variant],
    kept: Option<SwiftType>,
}

/// The property that reads and writes the field `index` of `variant`, of a value Rust has seen
/// is of the variant, whose case holds `held` values: its fields, and the destructor it keeps
/// after them, which a write keeps as it is.
fn field_accessor(variant: &Variant, index: usize, ty: SwiftType, held: usize) -> Declaration {
    let read: Vec<Option<String>> = (0..held)
        .map(|position| (position == index).then(|| "field".to_owned()))
        .collect();
    let kept: Vec<Option<String>> = (0..held)
        .map(|position| (position != index).then(|| format!("field{position}")))
        .collect();
    let values: Vec<Expression> = (0..held)
        .map(|position| {
            if position == index {
                Expression::name("newValue")
            } else {
                Expression::Name(format!("field{position}"))
            }
        })
        .collect();
    Declaration::Computed {
        name: accessor(variant, index),
        ty,
        get: vec![
            Statement::IfCase {
                case: variant.name.clone(),
                bindings: read,
                value: Expression::SelfValue,
                then: vec![Statement::Return(Some(Expression::name("field")))],
            },
            unmatched(),
        ],
        set: Some(vec![Statement::IfCase {
            case: variant.name.clone(),
            bindings: kept,
            value: Expression::SelfValue,
            then: vec![Statement::Assign {
                target: Expression::SelfValue,
                value: case_value(variant, values),
            }],
        }]),
    }
}

/// Where a value would be of no variant, which Rust has checked never happens.
fn unmatched() -> Statement {
    Statement::Expression(Runtime::Panics.value().member("unmatched").call(Vec::new()))
}

/// The runtime's type of the handle of a value a pointer of the kind `pointer` reaches.
const fn handle_type(pointer: Pointer) -> IslandType {
    match pointer {
        Pointer::Thin => IslandType::Handle,
        Pointer::Wide => IslandType::WideHandle,
    }
}
