//! The function generated for an island function: it hands its arguments to the export of the
//! island it is reached through, which the crate's C module declares, and gives back what the
//! export answers. A value that is one value of the machine crosses as itself, as the C type
//! Swift imports as its type, and a slice of them or text as where its elements are and how many
//! (`slices.rs`); anything more crosses as bytes, each value written and read by the codec of its
//! type (`wire.rs`). What crosses into the island is the island's: the binding drops none of its
//! parameters.

mod lent;
mod slices;

use std::collections::BTreeSet;

use rydshift_ir::island::home::{Convention, DirectParam, Island, Scalar};
use rydshift_ir::island::shim::entry_exports;
use rydshift_ir::item::{Function, Lending};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::header::{c_function, island_key};
use super::wire::{decoded, encoded};
use crate::SwiftCodegen;
use crate::items::Member;
use crate::items::inout::member_place;
use crate::items::names::method_name;
use crate::paths::island_module;
use crate::runtime::Runtime;
use crate::runtime::island::{ENTRY_LABELS, IslandMember};
use crate::runtime::thrown::panics;
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Literal, Param, Statement,
    Type as SwiftType,
};
use crate::types::{float, integer};
use slices::{MUTABLE_POINTER, SHARED_POINTER};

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

/// A closure of `params` that makes `called` and gives what it gives, of the Swift type `given`.
fn closure_of(
    params: Vec<(String, SwiftType)>,
    called: Expression,
    given: SwiftType,
) -> Expression {
    let body = if given == SwiftType::unit() {
        Statement::Expression(called)
    } else {
        Statement::Return(Some(called))
    };
    Expression::Closure {
        params,
        throws: None,
        output: given,
        body: vec![body],
    }
}

/// A closure of no parameters that calls the export `export` of a call in bytes, which takes and
/// gives nothing.
fn export_call(export: &str) -> Expression {
    closure_of(
        Vec::new(),
        Expression::Name(c_function(export)).call(Vec::new()),
        SwiftType::unit(),
    )
}

/// The error of a value selected to cross as itself that cannot.
const NOT_DIRECT: &str = "rydshift: a value that is not one value of the machine was selected to cross to an island as one";

/// `Island.<member>`.
fn island_member(member: IslandMember) -> Expression {
    Runtime::Island.value().member(member.as_str())
}

impl SwiftCodegen<'_> {
    /// The C module of the crate's island, which the module's file imports.
    pub(crate) fn import_island(&self) -> Option<()> {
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
    /// `IslandEntries(key: .., outcome: .., ..)` of the C functions its header declares.
    pub(crate) fn island_entries(&self) -> Expression {
        let key = island_key(self.context.krate);
        let mut arguments = vec![Argument {
            label: Some("key".to_owned()),
            value: Expression::Literal(Literal::String(key.clone())),
        }];
        arguments.extend(
            ENTRY_LABELS
                .iter()
                .zip(entry_exports(&key))
                .map(|(label, export)| Argument {
                    label: Some((*label).to_owned()),
                    value: Expression::Name(c_function(&export)),
                }),
        );
        Runtime::IslandEntries.value().call_with(arguments)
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

    /// A copy of the value of a `Copy` type that stays in the island whose handle is `handle`:
    /// the island's export `export` copies it into a place of its own.
    pub(crate) fn island_copy(&self, export: &str, handle: Expression) -> Option<Expression> {
        self.import_island()?;
        Some(
            island_member(IslandMember::Copy)
                .call(vec![
                    self.island_entries(),
                    handle,
                    Expression::Name(c_function(export)),
                ])
                .tried(),
        )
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
            let passed = member_place(self.context, function, index);
            params.push(Param {
                escaping: true,
                label: None,
                name: bound.clone(),
                ty: match passed {
                    Some(pointee) => self.swift_inout_type(pointee, Some(place))?,
                    None => self.swift_type(&param.ty, Some(place))?,
                },
                inout: passed.is_some(),
            });
            let lending = if passed.is_some() {
                Lending::Passed
            } else {
                Lending::Kept
            };
            arguments.push((&param.ty, bound, lending));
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
            throws: Some(panics()),
            output: self.swift_type(&function.output, Some(place))?,
            requirements: Vec::new(),
            body: Some(body),
        }))
    }

    /// The Swift type a value of `ty` crosses as one value of the machine: the type the back end
    /// gives it, but for a `char`, which crosses as its scalar value.
    fn direct_type(&self, ty: &Type, place: SpanId) -> Option<SwiftType> {
        match Scalar::of(ty) {
            Some(scalar) => self.scalar_type(scalar, place),
            None => {
                self.error(place, NOT_DIRECT);
                None
            }
        }
    }

    /// The Swift type a value of the machine crosses as, which Swift imports its C type as.
    fn scalar_type(&self, scalar: Scalar, place: SpanId) -> Option<SwiftType> {
        match scalar {
            Scalar::Bool => Some(SwiftType::named("Swift", &["Bool"])),
            Scalar::Char => Some(SwiftType::named("Swift", &["UInt32"])),
            Scalar::Int(IntType::I128 | IntType::U128) => {
                self.error(
                    place,
                    "rydshift: a 128-bit integer was selected to cross to an island as one value of the machine",
                );
                None
            }
            Scalar::Int(int) => Some(integer(int)),
            Scalar::Float(float_type) => Some(float(float_type)),
        }
    }

    /// A call whose values each cross as themselves: `Island.call` runs the export and gives
    /// what it gave, once the island says it returned. A slice is lent around the export's call,
    /// each by a closure handed where its elements are, the first outermost.
    fn direct_call(
        &self,
        function: &Function,
        island: &Island,
        arguments: &[(&Type, String, Lending)],
        names: &mut Names,
        place: SpanId,
    ) -> Option<Vec<Statement>> {
        let mut values = Vec::new();
        let mut lent = Vec::new();
        for (ty, name, _) in arguments {
            let Some(param) = DirectParam::of(ty) else {
                self.error(place, NOT_DIRECT);
                return None;
            };
            let (member, pointer, element) = match param {
                DirectParam::Scalar(scalar) => {
                    self.scalar_type(scalar, place)?;
                    let value = Expression::name(name);
                    values.push(if scalar == Scalar::Char {
                        value.member("value")
                    } else {
                        value
                    });
                    continue;
                }
                DirectParam::Slice(Scalar::Char) => {
                    (IslandMember::LendChars, SHARED_POINTER, Scalar::Char)
                }
                DirectParam::Slice(element) => (IslandMember::LendSlice, SHARED_POINTER, element),
                DirectParam::SliceMut(Scalar::Char) => {
                    (IslandMember::LendMutChars, MUTABLE_POINTER, Scalar::Char)
                }
                DirectParam::SliceMut(element) => {
                    (IslandMember::LendMutSlice, MUTABLE_POINTER, element)
                }
                DirectParam::Text => (
                    IslandMember::LendText,
                    SHARED_POINTER,
                    Scalar::Int(IntType::U8),
                ),
            };
            let lending = self.lent_slice(
                member,
                pointer,
                element,
                Expression::name(name),
                names,
                place,
            )?;
            values.push(Expression::name(&lending.start));
            values.push(Expression::name(&lending.length));
            lent.push(lending);
        }
        let given = if function.output == Type::Unit {
            SwiftType::unit()
        } else {
            self.direct_type(&function.output, place)?
        };
        let called = lent.into_iter().rev().fold(
            Expression::Name(c_function(&island.export)).call(values),
            |called, lending| lending.around(called, given.clone()),
        );
        let called = island_member(IslandMember::Call)
            .call(vec![
                self.island_entries(),
                closure_of(Vec::new(), called, given),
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
                // A value no `char` is breaks what the island promises: the process ends.
                Statement::Expression(Runtime::Island.value().member("broken").call(vec![
                    Expression::Literal(Literal::String(
                        "the island's answer is a char that is no scalar value".to_owned(),
                    )),
                ])),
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
        arguments: &[(&Type, String, Lending)],
        names: &mut Names,
        place: SpanId,
    ) -> Option<Vec<Statement>> {
        let writer = names.fresh("writer");
        let changed = names.fresh("changed");
        let mut written = Vec::new();
        let mut written_back = Vec::new();
        for (ty, name, lending) in arguments {
            let lent = self.lent(ty, name, *lending, &changed, names, place)?;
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
        let export = export_call(&island.export);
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
                    escaping: true,
                    label: None,
                    name: changed,
                    ty: Runtime::IslandReader.ty(Vec::new()),
                    inout: true,
                }],
                throws: Some(panics()),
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
