//! What the witness of an impl of a trait of the standard library's names beside its methods,
//! where the runtime's protocol asks more of it than the trait does: a `BuildHasher`'s the witness
//! of its hasher's `Hasher`, an `IntoIterator`'s the drop of what it makes, and an `Ord`'s the
//! forms of its own `max`, `min` and `clamp` that generic code of values with glue asks.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::{AssociatedTypeValue, CallerKind, Function, Impl};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type as RustType};

use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::items::inout::passed_place;
use crate::runtime::{Runtime, panics};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Generic, Param, Relation,
    Requirement, Statement, Type,
};
use crate::types::changed_in_place;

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
    /// place. The requirement takes a `MutRef`, but a runtime object or a slice's window, which
    /// a `&mut` of one is written as: a copy of it reaches the same place.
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
            } else if passed_place(rust, position).is_some_and(|pointee| {
                changed_in_place(pointee) || matches!(pointee, RustType::Slice(_))
            }) {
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
        match trait_id {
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
            label: None,
            name: (*name).to_owned(),
            ty: value(),
            inout: false,
        })
        .collect();
    // The glue of what it drops, which the impl's own method drops itself.
    let glue = || Type::named("Glue", &[]);
    params.push(Param {
        label: None,
        name: "dropValue".to_owned(),
        ty: Type::Metatype(Box::new(glue())),
        inout: false,
    });
    if caller.tracks() || method == "clamp" {
        params.push(Param {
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
