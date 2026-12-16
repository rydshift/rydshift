//! Algebraic data types declared by the crate.

use super::call::ConstArgument;
use super::generics::{GenericArgument, GenericParamKind};
use super::symbol::SymbolId;
use super::types::{IntType, Type};

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdtKind {
    Struct,
    Enum,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Adt {
    pub symbol: SymbolId,
    /// The user `Drop::drop` method, when the type declares one.
    pub destructor: Option<SymbolId>,
    pub generics: super::generics::Generics,
    /// The projections its fields name, in its own parameters, as `Fuse<I>` names
    /// `<I as Iterator>::Item`: a `Type::Adt` of it holds each after its type arguments.
    pub projections: Vec<Type>,
    pub representation: Representation,
    /// Whether code outside this crate can name the type.
    pub reachable: bool,
}

/// What generated code knows of a type's values.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub enum Representation {
    /// Generated code builds its values and reads them, field by field.
    Fields(Fields),
    /// Its values stay in an island, and generated code holds each by a handle.
    Opaque(Opaque),
}

/// A struct or an enum as generated code builds it.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Fields {
    pub kind: AdtKind,
    /// The type of its variants' discriminants: the enum's `repr`, `isize` when it has none.
    pub discriminant: IntType,
    pub variants: Vec<Variant>,
}

/// A type whose values stay in an island.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Opaque {
    /// The export of the island that drops a value generated code lets go of. A type no
    /// island function gives a value of has none, and generated code never holds one.
    pub drop: Option<String>,
    /// The export that copies a value of a type that is `Copy` into a place of its own, which
    /// generated code holds as the copy. Such a value has no destructor, so generated code lets
    /// go of it when it no longer reaches it, through `drop`.
    pub copy: Option<String>,
    /// How a pointer to a value of the type reaches it, and so what its handle holds.
    pub pointer: Pointer,
    /// Whether each instance of the type lays out and drops its values as its own, so that each
    /// value records its instance where it is given.
    pub instances: crate::island::classification::handles::Instances,
}

/// How a pointer reaches a value.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pointer {
    /// By its address alone: the value is sized.
    Thin,
    /// By its address and a word of metadata, the length of the slice or text the value ends
    /// in or the vtable of the trait object it ends in: only the pointer knows its size.
    Wide,
}

impl Fields {
    /// Whether the type is an enum none of whose variants holds anything: a value of it is
    /// which variant it is and no more.
    pub fn is_fieldless_enum(&self) -> bool {
        self.kind == AdtKind::Enum
            && self
                .variants
                .iter()
                .all(|variant| variant.fields.is_empty())
    }
}

impl Adt {
    /// The type's fields, when generated code builds its values.
    pub fn fields(&self) -> Option<&Fields> {
        match &self.representation {
            Representation::Fields(fields) => Some(fields),
            Representation::Opaque(_) => None,
        }
    }

    /// Whether the type is an enum none of whose variants holds anything.
    pub fn is_fieldless_enum(&self) -> bool {
        self.fields().is_some_and(Fields::is_fieldless_enum)
    }

    /// How many of the arguments of a `Type::Adt` of it are its type arguments, before those of
    /// its projections.
    pub fn type_argument_count(&self) -> usize {
        self.generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .count()
    }

    /// The type of a field declared `declared` of a value of it at `arguments`, those of a
    /// `Type::Adt`: each projection it names is its argument, and each type parameter its own.
    pub fn field_type(
        &self,
        declared: &Type,
        arguments: &[Type],
        constants: &[ConstArgument],
    ) -> Type {
        if self.projections.is_empty() && self.generics.params.is_empty() {
            return declared.clone();
        }
        let projected = if self.projections.is_empty() || !declared.flags().has_projection() {
            std::borrow::Cow::Borrowed(declared)
        } else {
            let count = self.type_argument_count();
            std::borrow::Cow::Owned(declared.replaced(&|part| {
                let position = self.projections.iter().position(|known| known == part)?;
                arguments.get(count.saturating_add(position)).cloned()
            }))
        };
        if self.generics.params.is_empty() || !projected.flags().has_any_param() {
            return projected.into_owned();
        }
        // A const parameter is its argument wherever the field names it, as an array's length.
        projected.with_arguments(&|parameter| {
            let mut type_pos: usize = 0;
            let mut const_pos: usize = 0;
            for param in &self.generics.params {
                match param.kind {
                    GenericParamKind::Type => {
                        if param.id == *parameter {
                            return arguments.get(type_pos).cloned().map(GenericArgument::Type);
                        }
                        type_pos = type_pos.saturating_add(1);
                    }
                    GenericParamKind::Const(_) => {
                        if param.id == *parameter {
                            return constants
                                .get(const_pos)
                                .cloned()
                                .map(GenericArgument::Const);
                        }
                        const_pos = const_pos.saturating_add(1);
                    }
                }
            }
            None
        })
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Variant {
    pub name: String,
    /// What `as` and `discriminant_value` read of a value of the variant. A struct's one variant
    /// is zero.
    pub discriminant: Discriminant,
    pub fields: Vec<Field>,
}

/// A discriminant by magnitude and sign, of the type its enum's discriminants are of.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Discriminant {
    pub magnitude: u128,
    pub negative: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Field {
    /// `None` for tuple fields, whose position is their Rust name.
    pub name: Option<String>,
    pub ty: Type,
}
