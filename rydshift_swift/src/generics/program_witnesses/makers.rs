//! The maker of the function of a new value of a type of the program's, which a witness of a
//! trait that makes one makes it by: one the module declares, or one the code handing the value
//! registers where the type names its own parameter.

use super::super::callables::Called;
use super::super::programs::ProgramCallable;
use crate::SwiftCodegen;
use crate::paths;
use crate::runtime::{ProgramName, Runtime};
use crate::swift::{
    Declaration, Expression as SwiftExpression, Function as SwiftFunction, Param, Statement,
    Type as SwiftType,
};
use rydshift_ir::symbol::SpanId;

/// What a maker of the function of a new value of a type of the program's is keyed by: the
/// type, what holds it, and the witnesses of its function trait and its `Clone`.
pub(crate) type MakerKey = (SwiftType, SwiftType, Option<SwiftType>, Option<SwiftType>);

/// Whether `program`'s type or the function made of it names a parameter of the code that hands
/// it, which a maker the module declares cannot name.
pub(crate) fn names_parameters(program: &ProgramCallable) -> bool {
    let mut parameters = Vec::new();
    program.program.collect_parameters(&mut parameters);
    for ty in program.erased.params.iter().chain([&program.erased.output]) {
        ty.collect_parameters(&mut parameters);
    }
    !parameters.is_empty()
}

/// The type that says how generic code calls the function made of `program`.
pub(crate) fn called_by(program: &ProgramCallable) -> SwiftType {
    let name = match program.erased.called {
        Called::Fn => ProgramName::CalledByFn,
        Called::FnMut => ProgramName::CalledByFnMut,
        Called::FnOnce => ProgramName::CalledByFnOnce,
    };
    Runtime::Program(name).ty(Vec::new())
}

/// The name of the module's maker it declared `index`th.
fn maker_name(index: usize) -> String {
    format!("ProgramMade{index}")
}

impl SwiftCodegen<'_> {
    /// The maker of the function of a new value of `program`'s type, as generic code that makes
    /// one through a bound holds it: the module's, declared the first time it is asked for, or,
    /// where the type or the function names a parameter of the code that hands it, which no
    /// declaration of the module can name, the one that code registers as it hands it.
    pub(in crate::generics) fn program_maker(
        &self,
        program: &ProgramCallable,
        span: SpanId,
    ) -> Option<SwiftType> {
        let program_type = self.swift_type(&program.program, Some(span))?;
        let owning = self.program_owning_type(program, span)?;
        if names_parameters(program) {
            return Some(Runtime::Program(ProgramName::Registered).ty(vec![
                program_type,
                owning,
                called_by(program),
            ]));
        }
        let key = (
            program_type.clone(),
            owning.clone(),
            program.called.clone(),
            program.cloned.clone(),
        );
        let found = self
            .program_makers
            .borrow()
            .iter()
            .position(|(known, _)| *known == key);
        let index = match found {
            Some(index) => index,
            None => {
                let made = self.program_owned(SwiftExpression::name("value"), program, span)?;
                let index = self.program_makers.borrow().len();
                let declaration = Declaration::Witness {
                    name: maker_name(index),
                    generics: Vec::new(),
                    conforms: vec![Runtime::Program(ProgramName::Making).ty(Vec::new())],
                    requirements: Vec::new(),
                    members: vec![
                        Declaration::TypeAlias {
                            name: "Program".to_owned(),
                            ty: program_type.clone(),
                        },
                        Declaration::TypeAlias {
                            name: "Held".to_owned(),
                            ty: owning.clone(),
                        },
                        Declaration::Function(SwiftFunction {
                            name: "made".to_owned(),
                            is_static: true,
                            generics: Vec::new(),
                            params: vec![Param {
                                label: None,
                                name: "value".to_owned(),
                                ty: program_type,
                                inout: false,
                                escaping: true,
                            }],
                            throws: None,
                            output: owning,
                            requirements: Vec::new(),
                            body: Some(vec![Statement::Return(Some(made))]),
                        }),
                    ],
                };
                self.program_makers.borrow_mut().push((key, declaration));
                index
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(maker_name(index));
        Some(SwiftType::Named {
            path,
            arguments: Vec::new(),
        })
    }

    /// The statement that registers the maker of the function of a new value of `program`'s type,
    /// which generic code reads as `ProgramRegistered` (`program_maker`).
    pub(crate) fn program_maker_registration(
        &self,
        program: &ProgramCallable,
        span: SpanId,
    ) -> Option<Statement> {
        let program_type = self.swift_type(&program.program, Some(span))?;
        let owning = self.program_owning_type(program, span)?;
        let made = self.program_owned(SwiftExpression::name("value"), program, span)?;
        Some(Statement::Expression(
            SwiftExpression::TypeName(Runtime::Program(ProgramName::Makers).ty(Vec::new()))
                .member("register")
                .call(vec![
                    SwiftExpression::Metatype(program_type.clone()),
                    SwiftExpression::Metatype(owning.clone()),
                    SwiftExpression::Metatype(called_by(program)),
                    SwiftExpression::Closure {
                        params: vec![("value".to_owned(), program_type)],
                        throws: None,
                        output: owning,
                        body: vec![Statement::Return(Some(made))],
                    },
                ]),
        ))
    }

    /// The makers the module declares.
    pub(crate) fn program_maker_declarations(&self) -> Vec<Declaration> {
        self.program_makers
            .take()
            .into_iter()
            .map(|(_, declaration)| declaration)
            .collect()
    }
}
