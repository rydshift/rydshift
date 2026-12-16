//! The function generated for an island function: it hands its arguments to the export of the
//! island it is reached through, which the crate's C module declares, and gives back what the
//! export answers. A value that is one value of the machine crosses as itself, as the C type
//! Swift imports as its type, and a slice of them or text as where its elements are and how many
//! (`slices.rs`); anything more crosses as bytes, each value written and read by the codec of its
//! type (`wire.rs`). What crosses into the island is the island's: the binding drops none of its
//! parameters.

mod bytes;
mod instances;
mod lent;
mod proxied;
mod slices;
mod tracked;

use std::collections::BTreeSet;

use rydshift_ir::island::home::{Convention, DirectParam, Island, IslandExport, Scalar};
use rydshift_ir::island::manifest::export_name;
use rydshift_ir::item::{Function, Lending};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::header::{c_function, island_key};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::items::Member;
use crate::items::inout::member_place;
use crate::items::names::method_name;
use crate::paths::island_module;
use crate::runtime::island::{ENTRY_LABELS, IslandMember};
use crate::runtime::thrown::panics;
use crate::runtime::{IslandType, Runtime};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Literal, Param, Statement,
    Type as SwiftType,
};
use crate::types::{float, integer};
use slices::{MUTABLE_POINTER, SHARED_POINTER};

/// Each argument a binding hands on: its type in Rust, the name it is bound to, and whether it
/// is the place of what it borrows.
type BoundArguments<'island> = Vec<(&'island Type, String, Lending)>;

/// What gives a binding the names it declares, each declared once: its own, or the lowering of
/// the body it shares a scope with.
pub(super) trait FreshNames {
    /// A name for `wanted` the binding does not declare yet.
    fn fresh(&mut self, wanted: &str) -> String;
}

impl FreshNames for Lowering<'_, '_> {
    fn fresh(&mut self, wanted: &str) -> String {
        Lowering::fresh(self, wanted)
    }
}

/// The names a binding declares, each declared once.
#[derive(Default)]
struct Names(BTreeSet<String>);

impl FreshNames for Names {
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

/// The static of the crate's root namespace that holds the support entries of its island.
pub(super) const ISLAND_ENTRIES: &str = "_islandEntries";

/// The error of a value selected to cross as itself that cannot.
const NOT_DIRECT: &str = "rydshift: a value that is not one value of the machine was selected to cross to an island as one";

/// `Island.<member>`.
fn island_member(member: IslandMember) -> Expression {
    Runtime::Island(IslandType::Island)
        .value()
        .member(member.as_str())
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

    /// The support entries of the island the crate calls into, which its root namespace holds.
    pub(crate) fn island_entries(&self) -> Expression {
        Expression::path(crate::paths::ROOT, &[ISLAND_ENTRIES])
    }

    /// The support entries of the island the crate calls into, under the crate's key:
    /// `IslandEntries(key: .., outcome: .., ..)` of the C functions its header declares.
    pub(super) fn island_entries_made(&self) -> Expression {
        let key = island_key(self.context.krate);
        let mut arguments = vec![Argument {
            label: Some("key".to_owned()),
            value: Expression::Literal(Literal::String(key.clone())),
        }];
        arguments.extend(ENTRY_LABELS.iter().map(|(label, name)| Argument {
            label: Some((*label).to_owned()),
            value: Expression::Name(c_function(&export_name(&key, name))),
        }));
        Runtime::Island(IslandType::Entries)
            .value()
            .call_with(arguments)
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
    /// the island's export `export` copies it into a place of its own, which cannot panic.
    pub(crate) fn island_copy(&self, export: &str, handle: Expression) -> Option<Expression> {
        self.import_island()?;
        Some(island_member(IslandMember::Copy).call(vec![
            self.island_entries(),
            handle,
            Expression::Name(c_function(export)),
        ]))
    }

    /// Where `function` is in the source and the name Rust gives it, or an error.
    fn bound_name(&self, function: &Function) -> Option<(SpanId, String)> {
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
        Some((place, rust_name))
    }

    /// The parameters of the function generated for `function`, which `island` reaches, each
    /// with its type in Rust, its name and whether it is the place of what it borrows.
    fn binding_params<'island>(
        &self,
        function: &Function,
        island: &'island Island,
        names: &mut impl FreshNames,
        place: SpanId,
    ) -> Option<(Vec<Param>, BoundArguments<'island>)> {
        let mut params = Vec::new();
        let mut arguments = Vec::new();
        for (index, param) in island.params.iter().enumerate() {
            let bound = names.fresh(&param_name(&param.name, index));
            // A row of values the island keeps crosses as where its elements are, which no
            // place of translated code holds.
            let passed = member_place(self.context, function, index)
                .filter(|pointee| !self.kept_elements(pointee));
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
        Some((params, arguments))
    }

    /// The function generated for `function`, a member of `member`, which `island` reaches
    /// through `export`.
    pub(crate) fn island_binding(
        &self,
        function: &Function,
        island: &Island,
        export: &IslandExport,
        member: Member<'_>,
    ) -> Option<Declaration> {
        let (place, rust_name) = self.bound_name(function)?;
        let name = match member {
            Member::TraitImpl { trait_id, .. } => method_name(&rust_name, trait_id),
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitDefault(_) => rust_name,
        };
        self.import_island()?;
        let mut names = Names::default();
        let (params, arguments) = self.binding_params(function, island, &mut names, place)?;
        let body = self.whole_call(export, &function.output, &arguments, &mut names, place)?;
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

    /// A call of `export`, which takes and gives each value as it is and gives an `output`.
    fn whole_call(
        &self,
        export: &IslandExport,
        output: &Type,
        arguments: &[(&Type, String, Lending)],
        names: &mut impl FreshNames,
        place: SpanId,
    ) -> Option<Vec<Statement>> {
        match export.convention {
            Convention::Direct => self.direct_call(&export.name, output, arguments, names, place),
            Convention::Bytes => {
                self.bytes_call(
                    (export, output),
                    arguments,
                    names,
                    place,
                    None,
                )
            }
        }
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
        export: &str,
        output: &Type,
        arguments: &[(&Type, String, Lending)],
        names: &mut impl FreshNames,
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
        let given = if *output == Type::Unit {
            SwiftType::unit()
        } else {
            self.direct_type(output, place)?
        };
        let called = lent.into_iter().rev().fold(
            Expression::Name(c_function(export)).call(values),
            |called, lending| lending.around(called, given.clone()),
        );
        let called = island_member(IslandMember::Call)
            .call(vec![
                self.island_entries(),
                closure_of(Vec::new(), called, given),
            ])
            .tried();
        if *output == Type::Unit {
            return Some(vec![Statement::Expression(called)]);
        }
        // A `char` the island gives is a scalar value, which Swift asks of what it is given.
        if *output == Type::Char {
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
                Statement::Expression(island_member(IslandMember::Broken).call(vec![
                    Expression::Literal(Literal::String(
                        "the island's answer is a char that is no scalar value".to_owned(),
                    )),
                ])),
            ]);
        }
        Some(vec![Statement::Return(Some(called))])
    }
}
