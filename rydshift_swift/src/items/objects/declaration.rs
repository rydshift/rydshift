//! The struct a trait object of a trait of the crate's is, and the witnesses it has.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::item::{CallerKind, RequirementCaller};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, TraitObject, Type};

use super::WITNESS;
use super::shape::{Formatted, Inherited, ObjectMethod, ObjectShape, Receiver, fixing};
use crate::SwiftCodegen;
use crate::body::locations::CALLER;
use crate::drops::glues::{VALUE, drops_self};
use crate::runtime::{Runtime, panic_type};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};
use crate::types::changed_in_place;

/// The member of a trait object that drops the value it was made of, where it owns it.
const GLUE: &str = "glue";

/// A parameter of a witness's method, unlabelled.
fn param(name: &str, ty: SwiftType) -> Param {
    Param {
        label: None,
        name: name.to_owned(),
        ty,
        inout: false,
    }
}

/// The type of a formatting trait's `fmt` a trait object holds.
fn format_type() -> SwiftType {
    SwiftType::Function {
        params: vec![Runtime::Formatter.ty(Vec::new())],
        throws: Some(Box::new(panic_type())),
        output: Box::new(Runtime::FmtResult.ty(Vec::new())),
    }
}

/// The Swift types a closure of a trait object's vtable takes after the receiver, and gives.
pub(super) struct Signature {
    pub(super) params: Vec<SwiftType>,
    pub(super) output: SwiftType,
}

/// Each associated type of the trait `shape` is of, as the type parameter of the object's struct
/// that stands for it.
fn associated_parameters(shape: &ObjectShape<'_>) -> Vec<(AssociatedTypeId, Type)> {
    (0_u32..)
        .zip(&shape.associated)
        .map(|(index, associated)| {
            let parameter = GenericParamId {
                index,
                name: associated.name.clone(),
                is_self: false,
            };
            (associated.id.clone(), Type::Parameter(parameter))
        })
        .collect()
}

impl<'ir> SwiftCodegen<'ir> {
    /// What the closure of `method` of a trait object of the trait `symbol` takes and gives, the
    /// trait's associated types being those `fixed` says.
    pub(super) fn vtable_signature(
        &self,
        method: &ObjectMethod<'_>,
        symbol: SymbolId,
        fixed: &[(AssociatedTypeId, Type)],
        span: Option<SpanId>,
    ) -> Option<Signature> {
        let mut params = Vec::new();
        for ty in method.method.params.iter().skip(1) {
            params.push(self.swift_type(&fixing(ty, symbol, fixed), span)?);
        }
        // A trait object hands the location only where the trait declares the method tracked.
        if method.method.caller == RequirementCaller::Tracked {
            params.push(Runtime::Location.ty(Vec::new()));
        }
        let output = self.swift_type(&fixing(&method.method.output, symbol, fixed), span)?;
        Some(Signature { params, output })
    }

    pub(super) fn object_declaration(&self, shape: &ObjectShape<'ir>) -> Option<Declaration> {
        let span = self.symbol_span(shape.symbol);
        let (_, name) = self.object_name(shape.symbol, span)?;
        let opened = associated_parameters(shape);
        let object = self.object_type_of(shape.symbol, &opened, span)?;
        let mut fields = Vec::new();
        for method in &shape.methods {
            let signature = self.vtable_signature(method, shape.symbol, &opened, span)?;
            fields.push((
                method.field(),
                SwiftType::Function {
                    params: signature.params,
                    throws: Some(Box::new(panic_type())),
                    output: Box::new(signature.output),
                },
            ));
        }
        for supertrait in &shape.supertraits {
            let ty = match supertrait.inherited {
                Inherited::User(symbol) => self.object_type_of(symbol, &[], span)?,
                Inherited::Any => Runtime::DynAny.ty(Vec::new()),
            };
            fields.push((supertrait.field.clone(), ty));
        }
        for formatted in &shape.formats {
            fields.push((formatted.field(), format_type()));
        }
        fields.push((GLUE.to_owned(), glue_type()));
        let mut members: Vec<Declaration> = fields
            .iter()
            .map(|(field, ty)| Declaration::Stored {
                name: field.clone(),
                ty: ty.clone(),
            })
            .collect();
        members.push(Declaration::Initializer {
            params: fields
                .iter()
                .map(|(field, ty)| param(field, ty.clone()))
                .collect(),
            body: fields
                .iter()
                .map(|(field, _)| Statement::Assign {
                    target: Expression::SelfValue.member(field),
                    value: Expression::name(field),
                })
                .collect(),
        });
        members.push(Declaration::Function(SwiftFunction {
            name: "drop".to_owned(),
            is_static: false,
            generics: Vec::new(),
            params: Vec::new(),
            throws: Some(panic_type()),
            output: SwiftType::unit(),
            requirements: Vec::new(),
            body: Some(vec![Statement::Expression(
                Expression::SelfValue.member(GLUE).call(Vec::new()).tried(),
            )]),
        }));
        if shape.complete {
            members.push(self.object_witness_declaration(shape, &object, span)?);
        }
        for formatted in &shape.formats {
            members.push(format_witness(*formatted, &object));
        }
        Some(Declaration::Struct {
            name,
            generics: shape
                .associated
                .iter()
                .map(|associated| associated.name.clone())
                .collect(),
            requirements: Vec::new(),
            members,
        })
    }

    /// The object's `Witness`: each method calls the object's closure.
    fn object_witness_declaration(
        &self,
        shape: &ObjectShape<'ir>,
        object: &SwiftType,
        span: Option<SpanId>,
    ) -> Option<Declaration> {
        let Some(place) = span else {
            self.error_unplaced("rydshift: a trait with no place in the source");
            return None;
        };
        let protocol = self.witness_protocol(TraitId::User(shape.symbol), place)?;
        let dynamic = Type::TraitObject(TraitObject {
            trait_id: TraitId::User(shape.symbol),
            associated: Vec::new(),
        });
        let mut members = vec![Declaration::TypeAlias {
            name: "Value".to_owned(),
            ty: object.clone(),
        }];
        for method in &shape.methods {
            let (receiver, held) = match method.receiver {
                Receiver::Shared => (
                    Type::Reference {
                        mutable: false,
                        pointee: Box::new(dynamic.clone()),
                    },
                    Expression::name("param0"),
                ),
                Receiver::Mutable => (
                    Type::Reference {
                        mutable: true,
                        pointee: Box::new(dynamic.clone()),
                    },
                    if changed_in_place(&dynamic) {
                        Expression::name("param0")
                    } else {
                        Expression::name("param0").member("value")
                    },
                ),
                Receiver::Boxed => (
                    Type::Std(StdType::Box, vec![dynamic.clone()]),
                    Expression::name("param0").member("value"),
                ),
            };
            let mut params = vec![param("param0", self.swift_type(&receiver, span)?)];
            let mut arguments = Vec::new();
            for (position, ty) in method.method.params.iter().enumerate().skip(1) {
                let name = format!("param{position}");
                params.push(param(&name, self.swift_type(ty, span)?));
                arguments.push(Expression::Name(name));
            }
            if method.method.caller == RequirementCaller::Tracked {
                let location = Runtime::Location.ty(Vec::new());
                params.push(param(CALLER, location));
                arguments.push(Expression::name(CALLER));
            }
            let declared = Declaration::Function(SwiftFunction {
                name: method.name.clone(),
                is_static: true,
                generics: Vec::new(),
                params,
                throws: Some(panic_type()),
                output: self.swift_type(&method.method.output, span)?,
                requirements: Vec::new(),
                body: Some(vec![Statement::Return(Some(
                    held.member(&method.field()).call(arguments).tried(),
                ))]),
            });
            // The object's entry is Rust's shim, which tracks nothing itself.
            members.extend(self.caller_members(
                &declared,
                method.method.caller,
                CallerKind::Own,
            )?);
            members.push(declared);
        }
        // A default the trait's protocol has drops a value of its `Self` through its witness.
        if self
            .context
            .index
            .trait_item(shape.symbol)
            .is_some_and(drops_self)
        {
            members.push(self.associated_drop_function(VALUE, &dynamic, place)?);
        }
        Some(Declaration::Witness {
            name: WITNESS.to_owned(),
            generics: Vec::new(),
            conforms: vec![protocol],
            requirements: Vec::new(),
            members,
        })
    }
}

/// The object's `Display` or `Debug`: its `fmt` calls the one the object holds.
fn format_witness(formatted: Formatted, object: &SwiftType) -> Declaration {
    let fmt = SwiftFunction {
        name: "fmt".to_owned(),
        is_static: true,
        generics: Vec::new(),
        params: vec![
            param("value", object.clone()),
            param("formatter", Runtime::Formatter.ty(Vec::new())),
        ],
        throws: Some(panic_type()),
        output: Runtime::FmtResult.ty(Vec::new()),
        requirements: Vec::new(),
        body: Some(vec![Statement::Return(Some(
            Expression::name("value")
                .member(&formatted.field())
                .call(vec![Expression::name("formatter")])
                .tried(),
        ))]),
    };
    Declaration::Witness {
        name: formatted.witness().to_owned(),
        generics: Vec::new(),
        conforms: vec![formatted.protocol().ty(Vec::new())],
        requirements: Vec::new(),
        members: vec![
            Declaration::TypeAlias {
                name: "Value".to_owned(),
                ty: object.clone(),
            },
            Declaration::Function(fmt),
        ],
    }
}

/// The type of what drops the value a trait object was made of.
fn glue_type() -> SwiftType {
    SwiftType::Function {
        params: Vec::new(),
        throws: Some(Box::new(panic_type())),
        output: Box::new(SwiftType::unit()),
    }
}
