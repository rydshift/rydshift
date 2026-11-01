//! The function generated for an island function: it hands its arguments to the export of the
//! island it is reached through, which the crate's C module declares, and gives back what the
//! export answers. A value that is one value of the machine crosses as itself, as the C type
//! Swift imports as its type; anything more crosses as bytes, each value written and read by the
//! codec of its type (`wire.rs`). What crosses into the island is the island's: the binding
//! drops none of its parameters.

mod lent;

use std::collections::BTreeSet;

use rydshift_ir::island::home::{Convention, Island, Scalar};
use rydshift_ir::island::shim::entry_exports;
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::header::{c_function, island_key};
use super::wire::{decoded, encoded};
use crate::SwiftCodegen;
use crate::items::{Member, method_name};
use crate::paths::island_module;
use crate::runtime::island::{ENTRY_LABELS, IslandMember};
use crate::runtime::{Runtime, panic_type};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Literal, Param, Statement,
    Type as SwiftType,
};

/// The names a binding declares, each declared once.
#[derive(Default)]
struct Names(BTreeSet<String>);

impl Names {
    /// A name for `wanted` the binding does not declare yet.
    fn fresh(&mut self, wanted: &str) -> String {
        let mut name = wanted.to_owned();
        let mut suffix = 0_u32;
        while self.0.contains(&name) {
            suffix = suffix.saturating_add(1);
            name = format!("{wanted}_{suffix}");
        }
        self.0.insert(name.clone());
        name
    }
}

/// The Swift name of the parameter at `index` that Rust names `name`: the receiver is `this`, as
/// Swift reserves `self`, and one taken apart or left unnamed is named by its position.
fn param_name(name: &str, index: usize) -> String {
    match name.strip_prefix("r#").unwrap_or(name) {
        "self" => "this".to_owned(),
        "" | "_" => format!("argument{index}"),
        named => named.to_owned(),
    }
}

/// A closure of no parameters that calls the export `export` with `arguments`, giving what it
/// gives, of the Swift type `given`.
fn export_call(export: &str, arguments: Vec<Expression>, given: SwiftType) -> Expression {
    let called = Expression::Name(c_function(export)).call(arguments);
    let body = if given == SwiftType::unit() {
        Statement::Expression(called)
    } else {
        Statement::Return(Some(called))
    };
    Expression::Closure {
        params: Vec::new(),
        throws: None,
        output: given,
        body: vec![body],
    }
}

/// `Island.<member>`.
fn island_member(member: IslandMember) -> Expression {
    Runtime::Island.value().member(member.as_str())
}

impl SwiftCodegen<'_> {
    /// The C module of the crate's island, which the module's file imports.
    fn import_island(&self) -> Option<()> {
        match island_module(self.context.krate) {
            Ok(module) => {
                self.imports.borrow_mut().insert(module);
                Some(())
            }
            Err(message) => {
                self.error_unplaced(message);
                None
            }
        }
    }

    /// The support entries of the island the crate calls into, under the crate's key:
    /// `IslandEntries(outcome: .., ..)` of the C functions its header declares.
    fn island_entries(&self) -> Expression {
        let key = island_key(self.context.krate);
        Runtime::IslandEntries.value().call_with(
            ENTRY_LABELS
                .iter()
                .zip(entry_exports(&key))
                .map(|(label, export)| Argument {
                    label: Some((*label).to_owned()),
                    value: Expression::Name(c_function(&export)),
                })
                .collect(),
        )
    }

    /// The release of the value of a type that stays in the island whose handle is `handle`:
    /// the island's export `export` drops it, as a direct call.
    pub(crate) fn island_release(&self, export: &str, handle: Expression) -> Option<Statement> {
        self.import_island()?;
        Some(Statement::Expression(
            island_member(IslandMember::Release)
                .call(vec![
                    self.island_entries(),
                    handle,
                    Expression::Name(c_function(export)),
                ])
                .tried(),
        ))
    }

    /// The function generated for `function`, a member of `member`, which `island` reaches.
    pub(crate) fn island_binding(
        &self,
        function: &Function,
        island: &Island,
        member: Member<'_>,
    ) -> Option<Declaration> {
        let Some(place) = self.symbol_span(function.symbol) else {
            self.error_unplaced("rydshift: a function with no place in the source");
            return None;
        };
        let Some(rust_name) = self
            .context
            .index
            .item_name(self.context.krate, function.symbol)
        else {
            self.error_unplaced("rydshift: a function the symbol table does not name");
            return None;
        };
        let name = match member {
            Member::TraitImpl { trait_id, .. } => method_name(&rust_name, trait_id),
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitDefault(_) => rust_name,
        };
        self.import_island()?;
        let mut names = Names::default();
        let mut params = Vec::new();
        let mut arguments = Vec::new();
        for (index, param) in island.params.iter().enumerate() {
            let bound = names.fresh(&param_name(&param.name, index));
            params.push(Param {
                label: None,
                name: bound.clone(),
                ty: self.swift_type(&param.ty, Some(place))?,
                inout: false,
            });
            arguments.push((&param.ty, bound));
        }
        let body = match island.convention {
            Convention::Direct => {
                self.direct_call(function, island, &arguments, &mut names, place)?
            }
            Convention::Bytes => {
                self.bytes_call(function, island, &arguments, &mut names, place)?
            }
        };
        Some(Declaration::Function(SwiftFunction {
            name,
            is_static: true,
            generics: Vec::new(),
            params,
            throws: Some(panic_type()),
            output: self.swift_type(&function.output, Some(place))?,
            requirements: Vec::new(),
            body: Some(body),
        }))
    }

    /// The Swift type a value of `ty` crosses as one value of the machine: the type the back end
    /// gives it, but for a `char`, which crosses as its scalar value.
    fn direct_type(&self, ty: &Type, place: SpanId) -> Option<SwiftType> {
        match Scalar::of(ty) {
            Some(Scalar::Char) => Some(SwiftType::named("Swift", &["UInt32"])),
            Some(Scalar::Int(IntType::I128 | IntType::U128)) => {
                self.error(
                    place,
                    "rydshift: a 128-bit integer was selected to cross to an island as one value of the machine",
                );
                None
            }
            Some(Scalar::Bool | Scalar::Int(_) | Scalar::Float(_)) => {
                self.swift_type(ty, Some(place))
            }
            None => {
                self.error(
                    place,
                    "rydshift: a value that is not one value of the machine was selected to cross to an island as one",
                );
                None
            }
        }
    }

    /// A call whose values each cross as themselves: `Island.call` runs the export and gives
    /// what it gave, once the island says it returned.
    fn direct_call(
        &self,
        function: &Function,
        island: &Island,
        arguments: &[(&Type, String)],
        names: &mut Names,
        place: SpanId,
    ) -> Option<Vec<Statement>> {
        let mut values = Vec::new();
        for (ty, name) in arguments {
            self.direct_type(ty, place)?;
            let value = Expression::name(name);
            values.push(if Scalar::of(ty) == Some(Scalar::Char) {
                value.member("value")
            } else {
                value
            });
        }
        let given = if function.output == Type::Unit {
            SwiftType::unit()
        } else {
            self.direct_type(&function.output, place)?
        };
        let called = island_member(IslandMember::Call)
            .call(vec![
                self.island_entries(),
                export_call(&island.export, values, given),
            ])
            .tried();
        if function.output == Type::Unit {
            return Some(vec![Statement::Expression(called)]);
        }
        // A `char` the island gives is a scalar value, which Swift asks of what it is given.
        if function.output == Type::Char {
            let given = names.fresh("given");
            let scalar = names.fresh("scalar");
            return Some(vec![
                Statement::Let {
                    name: given.clone(),
                    ty: None,
                    value: Some(called),
                },
                Statement::IfCase {
                    case: "some".to_owned(),
                    bindings: vec![Some(scalar.clone())],
                    value: Expression::TypeName(self.swift_type(&Type::Char, Some(place))?)
                        .call(vec![Expression::Name(given)]),
                    then: vec![Statement::Return(Some(Expression::Name(scalar)))],
                },
                Statement::Expression(
                    Runtime::Panics
                        .value()
                        .member("raise")
                        .call(vec![Expression::Literal(Literal::String(
                            "the island's answer is a char that is no scalar value".to_owned(),
                        ))])
                        .tried(),
                ),
            ]);
        }
        Some(vec![Statement::Return(Some(called))])
    }

    /// A call whose values cross as bytes: each argument is written with the codec of its type,
    /// and the answer read with the codec of the function's. What a parameter that is a mutable
    /// reference borrows is written like any other value, and read back into the place it was
    /// borrowed from however the call ends, before the answer is read.
    fn bytes_call(
        &self,
        function: &Function,
        island: &Island,
        arguments: &[(&Type, String)],
        names: &mut Names,
        place: SpanId,
    ) -> Option<Vec<Statement>> {
        let writer = names.fresh("writer");
        let changed = names.fresh("changed");
        let mut written = Vec::new();
        let mut written_back = Vec::new();
        for (ty, name) in arguments {
            let lent = self.lent(ty, name, &changed, names, place)?;
            written.push(encoded(lent.codec, lent.value, &writer));
            written_back.extend(lent.back);
        }
        let begun = Some(island_member(IslandMember::Begin).call(Vec::new()));
        let mut body = vec![if written.is_empty() {
            Statement::Let {
                name: writer.clone(),
                ty: None,
                value: begun,
            }
        } else {
            Statement::Var {
                name: writer.clone(),
                ty: None,
                value: begun,
            }
        }];
        body.extend(written);
        let export = export_call(&island.export, Vec::new(), SwiftType::unit());
        let mut sent = vec![self.island_entries(), Expression::name(&writer), export];
        let send = if written_back.is_empty() {
            IslandMember::Send
        } else {
            let receive = names.fresh("receive");
            body.push(Statement::Local(SwiftFunction {
                name: receive.clone(),
                is_static: false,
                generics: Vec::new(),
                params: vec![Param {
                    label: None,
                    name: changed,
                    ty: Runtime::IslandReader.ty(Vec::new()),
                    inout: true,
                }],
                throws: Some(panic_type()),
                output: SwiftType::unit(),
                requirements: Vec::new(),
                body: Some(written_back),
            }));
            sent.push(Expression::Name(receive));
            IslandMember::SendChanging
        };
        let answered = island_member(send).call(sent).tried();
        let reader = names.fresh("reader");
        let finished = Statement::Expression(
            Expression::name(&reader)
                .member(IslandMember::Finish.as_str())
                .call(Vec::new())
                .tried(),
        );
        if function.output == Type::Unit {
            body.push(Statement::Let {
                name: reader,
                ty: None,
                value: Some(answered),
            });
            body.push(finished);
            return Some(body);
        }
        let value = names.fresh("value");
        body.push(Statement::Var {
            name: reader.clone(),
            ty: None,
            value: Some(answered),
        });
        // Typed, so an answer of `()` inside an optional is not inferred as one Swift warns of.
        body.push(Statement::Let {
            name: value.clone(),
            ty: Some(self.swift_type(&function.output, Some(place))?),
            value: Some(decoded(
                self.island_codec(&function.output, place)?,
                &reader,
            )),
        });
        body.push(finished);
        body.push(Statement::Return(Some(Expression::Name(value))));
        Some(body)
    }
}
