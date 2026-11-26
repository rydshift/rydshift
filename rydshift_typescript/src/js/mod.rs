//! Thin constructors over the oxc AST builder.
//!
//! Every lowering module builds output through these helpers, so node construction details
//! (spans, `raw` fields, arena interning) live in one place.

use oxc_allocator::{Allocator, ArenaVec, GetAllocator};
use oxc_ast::ast::{Statement, TSType};
use oxc_ast::builder::AstBuilder;
use oxc_ast::builder::GetAstBuilder;
use oxc_str::{Ident, Str};

mod expressions;
mod functions;
mod interfaces;
mod statements;
mod templates;
mod types;

/// A property of an object literal that reads and writes elsewhere: what its getter gives, and
/// the parameter of its setter and what the setter does with it, where it has one.
pub struct Accessor<'a> {
    pub key: String,
    pub read: oxc_ast::ast::Expression<'a>,
    pub write: Option<(Param<'a>, oxc_ast::ast::Expression<'a>)>,
}

/// A function's TypeScript shape: type parameters, parameters, return type and body.
pub struct Function<'a> {
    pub type_params: Vec<TypeParam<'a>>,
    pub params: Vec<Param<'a>>,
    pub return_type: TSType<'a>,
    pub body: Vec<Statement<'a>>,
}

#[derive(Clone, Copy)]
pub enum Visibility {
    Exported,
    Local,
}

/// A TypeScript type parameter, `name extends constraint = default`.
pub struct TypeParam<'a> {
    pub name: String,
    pub constraint: Option<TSType<'a>>,
    pub default: Option<TSType<'a>>,
}

impl<'a> TypeParam<'a> {
    pub fn unconstrained(names: &[String]) -> Vec<TypeParam<'a>> {
        names
            .iter()
            .map(|name| TypeParam {
                name: name.clone(),
                constraint: None,
                default: None,
            })
            .collect()
    }
}

pub struct Js<'a> {
    ast: AstBuilder<'a>,
}

impl<'a> GetAstBuilder<'a> for Js<'a> {
    type Builder = AstBuilder<'a>;

    fn builder(&self) -> &AstBuilder<'a> {
        &self.ast
    }
}

impl<'a> GetAllocator<'a> for Js<'a> {
    fn allocator(&self) -> &'a Allocator {
        self.ast.allocator()
    }
}

/// A function parameter: its binding name and optional type.
pub struct Param<'a> {
    pub name: String,
    pub ty: Option<TSType<'a>>,
    /// Whether a caller may leave it out.
    pub optional: bool,
}

impl<'a> Js<'a> {
    pub fn new(allocator: &'a Allocator) -> Self {
        Self {
            ast: AstBuilder::new(allocator),
        }
    }

    pub(super) fn ident_str(&self, name: &str) -> Ident<'a> {
        Ident::from_str_in(name, self)
    }

    pub(super) fn str(&self, value: &str) -> Str<'a> {
        Str::from_str_in(value, self)
    }

    pub fn vec<T>(&self, items: impl IntoIterator<Item = T>) -> ArenaVec<'a, T> {
        ArenaVec::from_iter_in(items, self)
    }
}

/// Whether `name` can be written as `a.name` and `{ name: .. }` without quoting.
pub fn is_identifier_name(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_' || first == '$')
        && characters.all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '$'
        })
}
