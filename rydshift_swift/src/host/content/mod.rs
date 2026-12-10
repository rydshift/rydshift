//! What conforms to a protocol of Swift's for a value of Rust's, where a trait stands for the
//! protocol and types conform to it themselves. The trait's protocol is witnessed as any trait's
//! is, and its witness says what conforms, `Content`, and makes it of a value: the value itself, or
//! the box of an impl of the crate's (`direct.rs`). The platform's own types conform as they are, a
//! tuple and `()` are what the protocol's builder makes of them, and an optional is Swift's; the
//! witness of each is declared beside the trait's protocol. Generic code holds the Rust value, which
//! becomes its content only where it crosses to the platform, made by Rust in its order, so no
//! builder reorders or skips what Rust evaluates.

mod asked;
mod declared;
mod params;

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::{Expression as RustExpression, ExpressionKind};
use rydshift_ir::generics::{ParamOwner, Placeholder, TraitRef};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};

/// The associated type of a witness that conforms to its protocol.
pub(super) const CONTENT: &str = "Content";

/// How a witness makes its `Content` of a value.
#[derive(Clone, Copy)]
pub(super) enum Making {
    /// Of a value handed over, which the content drops.
    Moved,
    /// Of a value lent, which its owner drops.
    Lent,
}

impl Making {
    pub(super) const ALL: [Making; 2] = [Making::Moved, Making::Lent];

    /// The function of the witness that does.
    fn function(self) -> &'static str {
        match self {
            Making::Moved => "content",
            Making::Lent => "lent",
        }
    }
}

/// The most parts of a tuple a builder makes one view of.
const PARTS: usize = 10;

/// What the platform's own witnesses of a trait are of.
#[derive(Clone, Copy)]
enum Platform {
    /// A type of the platform's, which conforms itself.
    Itself,
    /// A tuple of as many parts.
    Tuple(usize),
    Empty,
    Optional,
}

impl Platform {
    /// The name of the witness, beside the protocol of the trait `name`.
    fn witness(self, name: &str) -> String {
        match self {
            Platform::Itself => format!("{name}_Itself"),
            Platform::Tuple(parts) => format!("{name}_Tuple{parts}"),
            Platform::Empty => format!("{name}_Empty"),
            Platform::Optional => format!("{name}_Optional"),
        }
    }
}

/// `Content` of `witness`.
fn content_of(witness: SwiftType) -> SwiftType {
    witness.member(CONTENT, Vec::new())
}

/// `witness.content(value)`.
pub(super) fn made_by(witness: SwiftType, making: Making, value: Expression) -> Expression {
    Expression::TypeName(witness)
        .member(making.function())
        .call(vec![value])
}

/// `static func content(_ value: value) -> output`, which gives what `body` does.
pub(super) fn content_function(
    making: Making,
    value: SwiftType,
    output: SwiftType,
    body: Option<Vec<Statement>>,
) -> Declaration {
    Declaration::Function(SwiftFunction {
        name: making.function().to_owned(),
        is_static: true,
        generics: Vec::new(),
        params: vec![Param {
            escaping: true,
            label: None,
            name: "value".to_owned(),
            ty: value,
            inout: false,
        }],
        throws: None,
        output,
        requirements: Vec::new(),
        body,
    })
}

impl<'ir> Lowering<'ir, '_> {
    /// What conforms to the protocol `trait_id` stands for, of `value`, of `ty`, a reference to
    /// what is lent.
    pub(crate) fn content_value(
        &mut self,
        trait_id: SymbolId,
        value: Expression,
        ty: &Type,
        span: SpanId,
    ) -> Option<Expression> {
        let (making, ty) = match ty {
            Type::Reference { .. } => (Making::Lent, ty.peel_references()),
            owned => (Making::Moved, owned),
        };
        // A type of the platform's is its own content.
        if matches!(ty, Type::Host(_)) {
            return Some(value);
        }
        Some(made_by(
            self.module.content_witness(trait_id, ty, span)?,
            making,
            value,
        ))
    }

    /// What conforms for the type a static method of a protocol is called of, the first type argument
    /// of the call `expression` is, by `proofs`.
    pub(crate) fn conformer_type(
        &self,
        expression: &RustExpression,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftType> {
        let ExpressionKind::Call { call, .. } = &expression.kind else {
            self.module
                .error(span, "rydshift: a binding's operation outside its call");
            return None;
        };
        let Some(conformer) = call.type_arguments.first() else {
            self.module.error(
                span,
                "rydshift: a static method of a protocol called of no conformer",
            );
            return None;
        };
        let trait_id = proofs
            .iter()
            .find(|proof| proof.trait_ref.self_ty == *conformer)
            .and_then(|proof| match proof.trait_ref.trait_id {
                TraitId::User(symbol) => Some(symbol),
                TraitId::Std(_) => None,
            });
        let Some(trait_id) = trait_id else {
            self.module.error(
                span,
                "rydshift: a static method of a protocol called without the proof of its conformer",
            );
            return None;
        };
        self.module.content_type(trait_id, conformer, Some(span))
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// The Swift type of what conforms to the protocol `trait_id` stands for, of a value of `ty`.
    pub(crate) fn content_type(
        &self,
        trait_id: SymbolId,
        ty: &Type,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        Some(match ty {
            Type::Host(_) => self.swift_type(ty, span)?,
            // What stands for content in the glue of a type that names it.
            Type::Parameter(param)
                if param.owner == ParamOwner::Placeholder(Placeholder::GlueProjection) =>
            {
                self.swift_type(ty, span)?
            }
            // A structure's argument that is content already.
            Type::Projection {
                associated: AssociatedTypeId::Std(StdAssociatedType::Content),
                ..
            } => self.swift_type(ty, span)?,
            Type::Unit => self.empty_content(trait_id, span)?,
            Type::Tuple(parts) if parts.is_empty() => self.empty_content(trait_id, span)?,
            Type::Tuple(parts) => {
                let built = parts
                    .iter()
                    .map(|part| self.content_type(trait_id, part, span))
                    .collect::<Option<Vec<_>>>()?;
                let Some(builder) = self
                    .direct_conformance_of(trait_id)
                    .and_then(|conformance| conformance.builder.as_ref())
                else {
                    return self.no_content(span);
                };
                self.framework_type_at(&builder.tuple, vec![SwiftType::Tuple(built)], span)?
            }
            Type::Std(StdType::Option, arguments) => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![self.content_type(trait_id, arguments.first()?, span)?],
            },
            Type::Parameter(_) | Type::Projection { .. }
                if let Some(content) = self.proven_projection_type(&content(trait_id, ty)) =>
            {
                content
            }
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..) => {
                let declared = match ty {
                    Type::Adt(symbol, _, _) => self.symbol_span(*symbol),
                    Type::Never
                    | Type::Bool
                    | Type::Char
                    | Type::Str
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Parameter(_)
                    | Type::Projection { .. }
                    | Type::Reference { .. }
                    | Type::RawPointer { .. }
                    | Type::Array { .. }
                    | Type::Slice(_)
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Std(..)
                    | Type::Unit
                    | Type::Tuple(_)
                    | Type::Host(_) => None,
                };
                let Some(place) = span.or(declared).or_else(|| self.symbol_span(trait_id)) else {
                    return self.no_content(span);
                };
                content_of(self.content_witness(trait_id, ty, place)?)
            }
        })
    }

    /// The witness by which `ty` implements `trait_id`, which stands for a protocol a type conforms
    /// to itself. One of a type only the platform knows is
    /// inferred from the value it is handed beside.
    pub(crate) fn content_witness(
        &self,
        trait_id: SymbolId,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        match ty {
            Type::Host(_) => self.platform_type_witness(
                trait_id,
                Platform::Itself,
                vec![self.swift_type(ty, Some(span))?],
                span,
            ),
            Type::Unit => self.platform_type_witness(trait_id, Platform::Empty, Vec::new(), span),
            Type::Tuple(parts) => {
                let held = parts
                    .iter()
                    .map(|part| self.content_witness(trait_id, part, span))
                    .collect::<Option<Vec<_>>>()?;
                self.platform_type_witness(trait_id, tuple_of(parts.len()), held, span)
            }
            Type::Std(StdType::Option, arguments) => {
                let held = self.content_witness(trait_id, arguments.first()?, span)?;
                self.platform_type_witness(trait_id, Platform::Optional, vec![held], span)
            }
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..) => {
                if let Some(witness) = self.bound_projected_witness(&implementing(trait_id, ty)) {
                    return Some(witness);
                }
                let Some(proof) = self.context.index.content(trait_id, ty) else {
                    self.error(
                        span,
                        format!("rydshift: content whose conformance nothing proves; this is a bug in rydshift: {ty:?}"),
                    );
                    return None;
                };
                self.witness_type(proof, span)
            }
        }
    }

    /// The witness `proof` selects, of the platform's own conformance of one of its types, or its
    /// builder's of what Rust holds content in.
    pub(crate) fn platform_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let TraitId::User(trait_id) = proof.trait_ref.trait_id else {
            self.error(
                span,
                "rydshift: the platform's own impl of a trait of the standard library's",
            );
            return None;
        };
        let held = |proofs: &[Proof]| {
            proofs
                .iter()
                .filter(|nested| nested.trait_ref.trait_id == proof.trait_ref.trait_id)
                .map(|nested| self.witness_type(nested, span))
                .collect::<Option<Vec<_>>>()
        };
        match &proof.trait_ref.self_ty {
            Type::Tuple(parts) if !parts.is_empty() => self.platform_type_witness(
                trait_id,
                tuple_of(parts.len()),
                held(&proof.nested)?,
                span,
            ),
            Type::Std(StdType::Option, _) => {
                self.platform_type_witness(trait_id, Platform::Optional, held(&proof.nested)?, span)
            }
            ty => self.content_witness(trait_id, ty, span),
        }
    }

    /// The witness of `platform` of the trait `trait_id`, at `arguments`.
    fn platform_type_witness(
        &self,
        trait_id: SymbolId,
        platform: Platform,
        arguments: Vec<SwiftType>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(mut path) = self.context.index.path(self.context.krate, trait_id) else {
            self.error(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        let name = path.pop()?;
        path.push(platform.witness(&name));
        Some(SwiftType::Named { path, arguments })
    }

    /// What the builder of the protocol `trait_id` stands for makes of `()`.
    fn empty_content(&self, trait_id: SymbolId, span: Option<SpanId>) -> Option<SwiftType> {
        match self
            .direct_conformance_of(trait_id)
            .and_then(|conformance| conformance.builder.as_ref())
        {
            Some(builder) => self.framework_type(&builder.empty, span),
            None => self.no_content(span),
        }
    }

    fn no_content<T>(&self, span: Option<SpanId>) -> Option<T> {
        self.error_at(
            span,
            "rydshift: content of a type its protocol has no builder of",
        );
        None
    }
}

/// What a tuple of `parts` parts is to the platform.
fn tuple_of(parts: usize) -> Platform {
    if parts == 0 {
        Platform::Empty
    } else {
        Platform::Tuple(parts)
    }
}

/// `ty` as it implements `trait_id`.
fn implementing(trait_id: SymbolId, ty: &Type) -> TraitRef {
    TraitRef {
        trait_id: TraitId::User(trait_id),
        self_ty: ty.clone(),
        arguments: Vec::new(),
    }
}

/// What conforms for a value of `ty`, as its bound by `trait_id` says.
fn content(trait_id: SymbolId, ty: &Type) -> Type {
    Type::Projection {
        trait_ref: Box::new(implementing(trait_id, ty)),
        associated: AssociatedTypeId::Std(StdAssociatedType::Content),
    }
}
