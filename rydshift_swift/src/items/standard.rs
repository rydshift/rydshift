//! What the witness of an impl of a trait of the standard library's names beside its methods,
//! where the runtime's protocol asks more of it than the trait does: a `BuildHasher`'s the witness
//! of its hasher's `Hasher`, an `IntoIterator`'s the drop of what it makes, and an `Ord`'s the
//! forms of its own `max`, `min` and `clamp` that generic code of values with glue asks.

use rydshift_ir::adt::AdtKind;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::item::{AssociatedTypeValue, CallerKind, Function, Impl};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type as RustType};

use crate::SwiftCodegen;
use crate::body::adts::built;
use crate::drops::glues::VALUE;
use crate::items::inout::{passed_directly, passed_place};
use crate::items::{VARIANT, accessor, field_name};
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Generic, Param, Relation,
    Requirement, Statement, Type,
};

/// The methods of `Ord` an impl may write, each with the parameters generic code hands it beside
/// its receiver, and the form generic code of values with glue asks.
const CHOICES: [(&str, &[&str], &str); 3] = [
    ("max", &["other"], "maxDropping"),
    ("min", &["other"], "minDropping"),
    ("clamp", &["low", "high"], "clampDropping"),
];

impl SwiftCodegen<'_> {
    /// The runtime protocols predate `inout`. Their requirement forwards immediately to the
    /// impl's `inout` overload of `rust`, so the Rust method itself and every direct call use a
    /// place. The requirement takes a `MutRef`, including in its located overload, but a runtime
    /// object or a slice's window is copied because the copy reaches the same place.
    pub(super) fn standard_inout_adapter(
        &self,
        rust: &Function,
        declared: &Declaration,
    ) -> Option<Declaration> {
        let Declaration::Function(function) = declared else {
            return None;
        };
        if !function.params.iter().any(|param| param.inout) {
            return None;
        }
        let mut adapter = function.clone();
        let mut arguments = Vec::with_capacity(adapter.params.len());
        let mut copies = Vec::new();
        for (position, param) in adapter.params.iter_mut().enumerate() {
            let value = Expression::name(&param.name);
            let value = if !param.inout {
                value
            } else if passed_place(rust, position).is_some_and(passed_directly) {
                param.inout = false;
                let copy = format!("{}_passed", param.name);
                copies.push(Statement::Var {
                    name: copy.clone(),
                    ty: Some(param.ty.clone()),
                    value: Some(value),
                });
                Expression::InOut(Box::new(Expression::name(&copy)))
            } else {
                param.ty = Runtime::MutRef.ty(vec![param.ty.clone()]);
                param.inout = false;
                Expression::InOut(Box::new(value.member("value")))
            };
            arguments.push(Argument {
                label: param.label.clone(),
                value,
            });
        }
        let called = Expression::Call {
            callee: Box::new(Expression::TypeName(Type::Conforming).member(&adapter.name)),
            arguments,
        }
        .tried();
        copies.push(Statement::Return(Some(called)));
        adapter.body = Some(copies);
        Some(Declaration::Function(adapter))
    }

    /// What the witness of `implementation`, an impl of `trait_id`, names for the runtime's
    /// protocol beyond what the trait declares.
    pub(super) fn standard_members(
        &self,
        implementation: &Impl,
        trait_id: TraitId,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut members = Vec::new();
        // A `clone_from` the impl leaves to the trait is `*self = source.clone()`, which drops
        // what the place held: the witness's own where the type has glue, as code generic over
        // the bound, a collection's `clone_from` among it, calls it.
        let clones_from_by_default = trait_id == TraitId::Std(StdTrait::Clone)
            && !implementation
                .functions
                .iter()
                .any(|function| self.symbol_name(function.symbol).as_deref() == Some("clone_from"))
            && self.has_glue(&implementation.self_ty, place)?;
        if clones_from_by_default {
            members.push(self.clone_from_member(implementation, place)?);
        }
        match trait_id {
            TraitId::Std(StdTrait::Copy) => {
                members.push(self.copy_member(implementation, place)?);
            }
            // The witness of the `Hasher` of what it builds.
            TraitId::Std(StdTrait::BuildHasher) => {
                let built =
                    self.associated_value(implementation, StdAssociatedType::Hasher, place)?;
                let Some(hashing) = built
                    .proofs
                    .iter()
                    .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Hasher))
                else {
                    self.error(
                        place,
                        "rydshift: a trait impl without the proof of a bound its associated type declares",
                    );
                    return None;
                };
                members.push(Declaration::TypeAlias {
                    name: "Hashing".to_owned(),
                    ty: self.witness_type(hashing, place)?,
                });
            }
            // Generic code that owns what `into_iter` made drops it through the witness, and an
            // iterable it never made into one too.
            TraitId::Std(StdTrait::IntoIterator) => {
                let made =
                    self.associated_value(implementation, StdAssociatedType::IntoIter, place)?;
                members.push(self.given_drop_member(
                    StdAssociatedType::IntoIter,
                    &made.ty,
                    place,
                )?);
                members.push(self.associated_drop_function(
                    VALUE,
                    &implementation.self_ty,
                    place,
                )?);
            }
            // An impl's own `max`, `min` or `clamp` drops what it does not give back itself.
            TraitId::Std(StdTrait::Ord) => {
                for (method, others, dropping) in CHOICES {
                    let written = implementation.functions.iter().find(|function| {
                        self.symbol_name(function.symbol).as_deref() == Some(method)
                    });
                    if let Some(written) = written {
                        members.push(chosen_by_own(method, others, dropping, written.caller));
                    }
                }
            }
            TraitId::Std(_) | TraitId::User(_) => {}
        }
        Some(members)
    }

    /// `CloneWitness.cloneFrom` of an impl that writes none, of a type with glue: the clone of the
    /// source in the place, and what the place held dropped.
    fn clone_from_member(&self, implementation: &Impl, place: SpanId) -> Option<Declaration> {
        let value_type = self.swift_type(&implementation.self_ty, Some(place))?;
        let glue = self.dropping_closure(&implementation.self_ty, place)?;
        let param = |name: &str, label: Option<&str>, ty: Type, inout: bool| Param {
            escaping: true,
            label: label.map(str::to_owned),
            name: name.to_owned(),
            ty,
            inout,
        };
        let made = Expression::name("Self")
            .member("clone")
            .call_with(vec![
                Argument::unlabelled(Expression::name("source")),
                Argument {
                    label: Some("at".to_owned()),
                    value: Expression::name("location"),
                },
            ])
            .tried();
        Some(Declaration::Function(SwiftFunction {
            name: "cloneFrom".to_owned(),
            is_static: true,
            generics: Vec::new(),
            params: vec![
                param("value", None, value_type.clone(), true),
                param("source", None, value_type.clone(), false),
                param(
                    "location",
                    Some("at"),
                    Runtime::Location.ty(Vec::new()),
                    false,
                ),
            ],
            throws: Some(panics()),
            output: Type::unit(),
            requirements: Vec::new(),
            body: Some(vec![
                Statement::Let {
                    name: "made".to_owned(),
                    ty: None,
                    value: Some(made),
                },
                Statement::Let {
                    name: "held".to_owned(),
                    ty: None,
                    value: Some(Expression::name("value")),
                },
                Statement::Assign {
                    target: Expression::name("value"),
                    value: Expression::name("made"),
                },
                // Bound first: a closure on a line of its own is a trailing closure of the line
                // before.
                Statement::Let {
                    name: "dropping".to_owned(),
                    ty: None,
                    value: Some(glue),
                },
                Statement::Expression(
                    Expression::name("dropping")
                        .call(vec![Expression::name("held")])
                        .tried(),
                ),
            ]),
        }))
    }

    /// `CopyWitness.copy` for a derived impl, rebuilding every field whose bound's witness may
    /// remake closure state.
    fn copy_member(&self, implementation: &Impl, place: SpanId) -> Option<Declaration> {
        let value = Expression::name("value");
        let mut body = Vec::new();
        let copied = self.copy_impl_value(
            value,
            &implementation.self_ty,
            &implementation.copy_parts,
            place,
            &mut body,
            0,
        )?;
        body.push(Statement::Return(Some(copied)));
        let value_type = self.swift_type(&implementation.self_ty, Some(place))?;
        Some(Declaration::Function(SwiftFunction {
            name: "copy".to_owned(),
            is_static: true,
            generics: Vec::new(),
            params: vec![Param {
                escaping: true,
                label: None,
                name: "value".to_owned(),
                ty: value_type.clone(),
                inout: false,
            }],
            throws: None,
            output: value_type,
            requirements: Vec::new(),
            body: Some(body),
        }))
    }

    fn copy_impl_value(
        &self,
        value: Expression,
        ty: &RustType,
        proofs: &[Proof],
        place: SpanId,
        out: &mut Vec<Statement>,
        depth: usize,
    ) -> Option<Expression> {
        if let Some(proof) = proofs.iter().find(|proof| proof.trait_ref.self_ty == *ty) {
            return Some(
                Expression::TypeName(self.witness_type(proof, place)?)
                    .member("copy")
                    .call(vec![value]),
            );
        }
        if let RustType::Std(
            rydshift_ir::std_item::StdType::Reverse
            | rydshift_ir::std_item::StdType::Bound
            | rydshift_ir::std_item::StdType::Poll
            | rydshift_ir::std_item::StdType::SendError
            | rydshift_ir::std_item::StdType::TrySendError
            | rydshift_ir::std_item::StdType::RangeTo
            | rydshift_ir::std_item::StdType::RangeToInclusive,
            parts,
        ) = ty
            && let Some(held) = parts.first()
        {
            let witness = self.copy_part_witness(ty, held, proofs, place)?;
            return Some(
                Expression::TypeName(witness)
                    .member("copy")
                    .call(vec![value]),
            );
        }
        let RustType::Adt(symbol, arguments, _) = ty else {
            return Some(value);
        };
        let Some(adt) = self.context.index.adt(*symbol) else {
            self.error(place, "rydshift: a copied type the crate does not declare");
            return None;
        };
        let Some(fields) = adt.fields() else {
            self.error(
                place,
                "rydshift: a copied type whose fields the crate does not hold",
            );
            return None;
        };
        let swift_type = self.swift_type(ty, Some(place))?;
        let copied_variant = |variant: &rydshift_ir::adt::Variant,
                              source: Expression,
                              statements: &mut Vec<Statement>|
         -> Option<Expression> {
            let mut copied = Vec::new();
            for (index, field) in variant.fields.iter().enumerate() {
                let member = if fields.kind == AdtKind::Struct {
                    field_name(field, index)
                } else {
                    accessor(variant, index)
                };
                let field_type = adt.field_type(&field.ty, arguments);
                copied.push((
                    index,
                    self.copy_impl_value(
                        source.clone().member(&member),
                        &field_type,
                        proofs,
                        place,
                        statements,
                        depth.saturating_add(1),
                    )?,
                ));
            }
            Some(built(
                fields.kind,
                variant,
                swift_type.clone(),
                copied,
                None,
            ))
        };
        if fields.kind == AdtKind::Struct {
            let Some(variant) = fields.variants.first() else {
                self.error(place, "rydshift: a copied struct with no variant");
                return None;
            };
            return copied_variant(variant, value, out);
        }
        let result = format!("copied{depth}");
        out.push(Statement::Let {
            name: result.clone(),
            ty: Some(swift_type.clone()),
            value: None,
        });
        let mut arms = Vec::new();
        for variant in &fields.variants {
            let mut statements = Vec::new();
            let copied = copied_variant(variant, value.clone(), &mut statements)?;
            statements.push(Statement::Assign {
                target: Expression::name(&result),
                value: copied,
            });
            arms.push(statements);
        }
        let Some(default) = arms.pop() else {
            self.error(place, "rydshift: a copied enum with no variant");
            return None;
        };
        if arms.is_empty() {
            out.extend(default);
        } else {
            out.push(Statement::Switch {
                value: value.member(VARIANT),
                cases: (0_u128..)
                    .zip(arms)
                    .map(|(position, statements)| {
                        (
                            crate::swift::Literal::Integer {
                                magnitude: position,
                                negative: false,
                            },
                            statements,
                        )
                    })
                    .collect(),
                default,
            });
        }
        Some(Expression::name(&result))
    }

    fn copy_part_witness(
        &self,
        ty: &RustType,
        held: &RustType,
        proofs: &[Proof],
        place: SpanId,
    ) -> Option<Type> {
        let Some(proof) = proofs.iter().find(|proof| proof.trait_ref.self_ty == *held) else {
            self.error(
                place,
                "rydshift: a derived Copy impl without its field's proof",
            );
            return None;
        };
        Some(
            self.swift_type(ty, Some(place))?
                .member("Copy", vec![self.witness_type(proof, place)?]),
        )
    }

    /// The value `implementation` gives its trait's associated type `associated`.
    fn associated_value<'held>(
        &self,
        implementation: &'held Impl,
        associated: StdAssociatedType,
        place: SpanId,
    ) -> Option<&'held AssociatedTypeValue> {
        let found = implementation
            .associated_types
            .iter()
            .find(|value| value.id == AssociatedTypeId::Std(associated));
        if found.is_none() {
            self.error(
                place,
                "rydshift: a trait impl without an associated type its trait declares",
            );
        }
        found
    }
}

/// The member `dropping` of an `Ord` witness whose impl writes its own `method`: the impl's own,
/// handed the receiver and `others`, which drops what it does not give back.
fn chosen_by_own(method: &str, others: &[&str], dropping: &str, caller: CallerKind) -> Declaration {
    let value = || Type::named("Value", &[]);
    let names: Vec<&str> = std::iter::once("value")
        .chain(others.iter().copied())
        .collect();
    let mut params: Vec<Param> = names
        .iter()
        .map(|name| Param {
            escaping: true,
            label: None,
            name: (*name).to_owned(),
            ty: value(),
            inout: false,
        })
        .collect();
    // The glue of what it drops, which the impl's own method drops itself.
    let glue = || Type::named("Glue", &[]);
    params.push(Param {
        escaping: true,
        label: None,
        name: "dropValue".to_owned(),
        ty: Type::Metatype(Box::new(glue())),
        inout: false,
    });
    if caller.tracks() || method == "clamp" {
        params.push(Param {
            escaping: true,
            label: Some("at".to_owned()),
            name: "caller".to_owned(),
            ty: Runtime::Location.ty(Vec::new()),
            inout: false,
        });
    }
    let mut arguments: Vec<Argument> = names
        .iter()
        .copied()
        .map(Expression::name)
        .map(Argument::unlabelled)
        .collect();
    if caller.tracks() {
        arguments.push(Argument {
            label: Some("at".to_owned()),
            value: Expression::name("caller"),
        });
    }
    Declaration::Function(SwiftFunction {
        name: dropping.to_owned(),
        is_static: true,
        generics: vec![Generic {
            name: "Glue".to_owned(),
            conforms: Some(Runtime::DropGlue.ty(Vec::new())),
        }],
        params,
        throws: Some(panics()),
        output: value(),
        requirements: vec![Requirement {
            left: glue().member("Value", Vec::new()),
            relation: Relation::Same,
            right: value(),
        }],
        body: Some(vec![Statement::Return(Some(
            Expression::Call {
                callee: Box::new(Expression::TypeName(Type::Conforming).member(method)),
                arguments,
            }
            .tried(),
        ))]),
    })
}
