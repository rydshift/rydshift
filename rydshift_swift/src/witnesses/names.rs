//! The names of types `PhantomData`'s `Debug` writes, as rustc writes them: a witness is a type,
//! so each name a module formats is a caseless enum of its namespace that gives it.

use crate::SwiftCodegen;
use crate::paths;
use crate::runtime::Runtime;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Literal, Statement, Type as SwiftType,
};

/// The enum that gives the `index`th name a module formats.
fn type_name_enum(index: usize) -> String {
    format!("type_name_{index}")
}

impl SwiftCodegen<'_> {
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
