//! The names of types `PhantomData`'s `Debug` writes, as rustc writes them, and the identities
//! `Any` gives, rustc's `TypeId` hashes: a witness is a type, so each name a module formats and
//! each identity it names is a caseless enum of its namespace that gives it.

use rydshift_ir::call::TypeIdentity;

use crate::SwiftCodegen;
use crate::paths;
use crate::runtime::Runtime;
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Literal, Statement,
    Type as SwiftType,
};

/// The enum that gives the `index`th name a module formats.
fn type_name_enum(index: usize) -> String {
    format!("type_name_{index}")
}

/// The enum that gives the `index`th identity a module names.
fn type_identity_enum(index: usize) -> String {
    format!("type_identity_{index}")
}

/// `TypeId(low:high:)` of `identity`, its two words as Rust's holds them.
pub(crate) fn type_id_value(identity: TypeIdentity) -> Expression {
    let word = |label: &str, word: u64| Argument {
        label: Some(label.to_owned()),
        value: Expression::Literal(Literal::Integer {
            magnitude: u128::from(word),
            negative: false,
        }),
    };
    Expression::TypeName(Runtime::TypeId.ty(Vec::new())).call_with(vec![
        word("low", identity.low()),
        word("high", identity.high()),
    ])
}

impl SwiftCodegen<'_> {
    /// The witness of `TypeIdentity` that gives `identity`, declared once in this module.
    pub(crate) fn type_identity_witness(&self, identity: TypeIdentity) -> SwiftType {
        let mut identities = self.type_identities.borrow_mut();
        let index = identities
            .iter()
            .position(|known| *known == identity)
            .unwrap_or_else(|| {
                identities.push(identity);
                identities.len().saturating_sub(1)
            });
        let mut path = paths::namespace(self.module);
        path.push(type_identity_enum(index));
        SwiftType::Named {
            path,
            arguments: Vec::new(),
        }
    }

    /// The enums of the identities this module's witnesses name.
    pub(crate) fn type_identity_declarations(&self) -> Vec<Declaration> {
        self.type_identities
            .borrow()
            .iter()
            .enumerate()
            .map(|(index, identity)| Declaration::Witness {
                name: type_identity_enum(index),
                generics: Vec::new(),
                conforms: vec![Runtime::TypeIdentity.ty(Vec::new())],
                requirements: Vec::new(),
                members: vec![Declaration::Function(SwiftFunction {
                    name: "id".to_owned(),
                    is_static: true,
                    generics: Vec::new(),
                    params: Vec::new(),
                    throws: None,
                    output: Runtime::TypeId.ty(Vec::new()),
                    requirements: Vec::new(),
                    body: Some(vec![Statement::Return(Some(type_id_value(*identity)))]),
                })],
            })
            .collect()
    }

    /// The witness of `TypeName` that gives `name`, declared once in this module.
    pub(crate) fn type_name_witness(&self, name: &str) -> SwiftType {
        let mut names = self.type_names.borrow_mut();
        let index = names
            .iter()
            .position(|known| known == name)
            .unwrap_or_else(|| {
                names.push(name.to_owned());
                names.len().saturating_sub(1)
            });
        let mut path = paths::namespace(self.module);
        path.push(type_name_enum(index));
        SwiftType::Named {
            path,
            arguments: Vec::new(),
        }
    }

    /// The enums of the names this module's witnesses format.
    pub(crate) fn type_name_declarations(&self) -> Vec<Declaration> {
        self.type_names
            .borrow()
            .iter()
            .enumerate()
            .map(|(index, name)| Declaration::Witness {
                name: type_name_enum(index),
                generics: Vec::new(),
                conforms: vec![Runtime::TypeName.ty(Vec::new())],
                requirements: Vec::new(),
                members: vec![Declaration::Function(SwiftFunction {
                    name: "name".to_owned(),
                    is_static: true,
                    generics: Vec::new(),
                    params: Vec::new(),
                    throws: None,
                    output: Runtime::Str.ty(Vec::new()),
                    requirements: Vec::new(),
                    body: Some(vec![Statement::Return(Some(
                        Runtime::Str
                            .value()
                            .call(vec![Expression::Literal(Literal::String(name.clone()))]),
                    ))]),
                })],
            })
            .collect()
    }
}
