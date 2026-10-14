//! An island function as generated code has it: a function that hands its arguments to an
//! export of the crate's island and reads the answer. The island is loaded by a module of
//! its own, which every module with such a function imports it from.

mod wire;

use wire::untyped;

use oxc_ast::ast::{Expression as JsExpression, Statement};

use super::TsCodegen;
use super::js::{Function as JsFunction, Param as JsParam};
use super::names::value_case;
use super::paths::{island_file_name, island_loader_file};
use super::runtime::island::{CodecMethod, ISLAND_BINDING, IslandMember};
use super::runtime::javascript::ReferenceField;
use super::runtime::library::library_member;
use super::runtime::vec::VecMethod;
use super::runtime::{RUNTIME_MODULE, RuntimeValue, ScalarMethod};
use crate::codegen::traits::{Codegen, OutputFile};
use crate::ir::island::{Convention, Island, Scalar};
use crate::ir::item::{Code, Function, Item};
use crate::ir::std_item::StdType;
use crate::ir::std_item::library::LibraryFunction;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;
use crate::ir::{Crate, CrateKind};
use crate::island::manifest::{Unit, crate_key};

/// Whether any function of the crate is reached through an island.
pub(super) fn has_island(krate: &Crate) -> bool {
    let is_island = |function: &Function| matches!(function.code, Code::Island(_));
    krate
        .modules
        .iter()
        .flat_map(|module| &module.items)
        .any(|item| match item {
            Item::Function(function) => is_island(function),
            Item::Impl(implementation) => implementation.functions.iter().any(is_island),
            Item::Trait(trait_item) => trait_item
                .methods
                .iter()
                .filter_map(|method| method.default.as_ref())
                .any(is_island),
            Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => false,
        })
}

/// The module that loads the crate's island and exports it. The island is a file beside the
/// module, and is there before anything that imports the module runs. A binary's island is
/// the program's, and holds the island functions of its library too: the binary claims it,
/// and its library's module loads that in place of its own.
pub(super) fn island_loader(krate: &Crate) -> OutputFile {
    let namespace = RuntimeValue::Island.as_str();
    let (unit, load) = match krate.kind {
        CrateKind::Library => (Unit::Library, IslandMember::Load),
        CrateKind::Binary { .. } => (Unit::Binary, IslandMember::Claim),
    };
    OutputFile {
        path: island_loader_file(krate),
        code: format!(
            "import {{ {namespace} }} from \"{RUNTIME_MODULE}\";\n\nexport const {ISLAND_BINDING} = await {namespace}.{load}(new URL(\"./{file}\", import.meta.url), \"{key}\");\n",
            load = load.as_str(),
            file = island_file_name(krate),
            key = crate_key(unit, &krate.name),
        ),
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The crate's island, under the name this module imports it by.
    pub(super) fn island_instance(&self) -> JsExpression<'a> {
        let mut local = self.island_local.borrow_mut();
        let name = local.get_or_insert_with(|| self.names.borrow_mut().fresh(ISLAND_BINDING));
        self.js.ident(name)
    }

    /// The function generated for one that is reached through an export of the island.
    pub(super) fn island_binding(&self, function: &Function, island: &Island) -> JsFunction<'a> {
        let span = self
            .krate
            .symbols
            .get(function.symbol)
            .map_or(SpanId(0), |symbol| symbol.span);
        let mut params = Vec::new();
        let mut body = Vec::new();
        for param in &island.params {
            let name = self.names.borrow_mut().fresh(&value_case(&param.name));
            // What code outside the crate hands in is checked here, as a function with a body
            // checks it: the island would take anything for a number.
            if function.reachable
                && let Some(namespace) = Self::boundary_namespace(&param.ty)
            {
                let expect = self.runtime_member(namespace, ScalarMethod::Expect.as_str());
                body.push(
                    self.js
                        .expr_stmt(self.js.call(expect, [self.js.ident(&name)])),
                );
            }
            params.push(JsParam {
                name,
                ty: Some(self.compile_type(&param.ty)),
                optional: false,
            });
        }
        let arguments = island
            .params
            .iter()
            .zip(&params)
            .map(|(param, bound)| (&param.ty, bound.name.as_str()));
        match island.convention {
            Convention::Direct => self.direct_call(function, island, arguments, span, &mut body),
            Convention::Bytes => self.bytes_call(function, island, arguments, span, &mut body),
        }
        JsFunction {
            type_params: Vec::new(),
            params,
            return_type: self.compile_type(&function.output),
            body,
        }
    }

    /// A call whose values each cross as themselves: the export takes each through its
    /// codec, and what it gives back is read through the codec of the function's type.
    fn direct_call<'call>(
        &self,
        function: &Function,
        island: &Island,
        arguments: impl Iterator<Item = (&'call Type, &'call str)>,
        span: SpanId,
        body: &mut Vec<Statement<'a>>,
    ) {
        let direct = |ty: &Type| {
            match Scalar::of(ty) {
            Some(scalar) => self.scalar_wire(scalar, span),
            None => self.rejected(
                span,
                "rydshift: a value that is not one value of the machine was selected to cross to an island as one",
            ),
        }
        };
        let mut lowered = vec![self.island_instance(), self.js.string(&island.export)];
        lowered.extend(arguments.map(|(ty, name)| {
            self.codec_call(direct(ty), CodecMethod::Lower, [self.js.ident(name)])
        }));
        let called = self.js.call(
            self.runtime_member(RuntimeValue::Island, IslandMember::Call.as_str()),
            lowered,
        );
        body.push(match &function.output {
            Type::Unit => self.js.expr_stmt(called),
            output => self.js.ret(Some(self.codec_call(
                direct(output),
                CodecMethod::Lift,
                [called],
            ))),
        });
    }

    /// A call whose values cross as bytes: each argument is written with the codec of its
    /// type, and the answer is read with the codec of the function's. What a parameter that
    /// is a mutable reference borrows is written like any other value, and read back into
    /// the place it was borrowed from before the answer is.
    fn bytes_call<'call>(
        &self,
        function: &Function,
        island: &Island,
        arguments: impl Iterator<Item = (&'call Type, &'call str)>,
        span: SpanId,
        body: &mut Vec<Statement<'a>>,
    ) {
        let member =
            |member: IslandMember| self.runtime_member(RuntimeValue::Island, member.as_str());
        let call = self.names.borrow_mut().fresh("call");
        let answer = self.names.borrow_mut().fresh("answer");
        let changed = self.names.borrow_mut().fresh("changed");
        body.push(self.js.let_decl(
            &call,
            None,
            Some(self.js.call(member(IslandMember::Begin), [])),
            true,
        ));
        let mut written_back = Vec::new();
        for (ty, name) in arguments {
            let lent = match ty {
                // A formatter crosses as how it formats, and what the island wrote to the one
                // it lent is written to it after the call, however the call ends.
                Type::Reference {
                    mutable: true,
                    pointee,
                } if matches!(**pointee, Type::Std(StdType::Formatter, _)) => Lent {
                    codec: self
                        .runtime_member(RuntimeValue::Island, IslandMember::Formatter.as_str()),
                    value: self.js.ident(name),
                    back: Some(self.js.expr_stmt(self.js.call(
                        self.runtime_member(RuntimeValue::Island, IslandMember::Formatted.as_str()),
                        [
                            self.js.ident(name),
                            self.codec_call(
                                self.runtime_member(
                                    RuntimeValue::Island,
                                    IslandMember::Text.as_str(),
                                ),
                                CodecMethod::Decode,
                                [self.js.ident(&changed)],
                            ),
                        ],
                    ))),
                },
                // A value that stays in the island is changed where it is: its handle is all
                // that crosses.
                Type::Reference {
                    mutable: true,
                    pointee,
                } if self.stays_in_island(pointee) => Lent {
                    codec: self.wire(pointee, span),
                    value: self.js.ident(name),
                    back: None,
                },
                Type::Reference {
                    mutable: true,
                    pointee,
                } => self.lent_to_change(pointee, name, &changed, span),
                _ => Lent {
                    codec: self.wire(ty, span),
                    value: self.js.ident(name),
                    back: None,
                },
            };
            body.push(self.js.expr_stmt(self.codec_call(
                lent.codec,
                CodecMethod::Encode,
                [self.js.ident(&call), lent.value],
            )));
            written_back.extend(lent.back);
        }
        let mut sent = vec![
            self.island_instance(),
            self.js.string(&island.export),
            self.js.ident(&call),
        ];
        let send = if written_back.is_empty() {
            IslandMember::Send
        } else {
            sent.push(self.js.arrow(vec![untyped(&changed)], None, written_back));
            IslandMember::SendChanging
        };
        body.push(
            self.js
                .let_decl(&answer, None, Some(self.js.call(member(send), sent)), true),
        );
        let finished = |answer: &str| {
            self.js.expr_stmt(
                self.js
                    .call(member(IslandMember::Finish), [self.js.ident(answer)]),
            )
        };
        if function.output == Type::Unit {
            body.push(finished(&answer));
            return;
        }
        let value = self.names.borrow_mut().fresh("value");
        let read = self.codec_call(
            self.wire(&function.output, span),
            CodecMethod::Decode,
            [self.js.ident(&answer)],
        );
        body.push(self.js.let_decl(&value, None, Some(read), true));
        body.push(finished(&answer));
        body.push(self.js.ret(Some(self.js.ident(&value))));
    }

    /// Whether a value of type `ty` stays in the island, generated code holding a handle.
    fn stays_in_island(&self, ty: &Type) -> bool {
        matches!(ty, Type::Adt(symbol, _) if self.index.adt(*symbol).is_some_and(|adt| adt.fields().is_none()))
    }

    /// How the argument `name`, a mutable reference to a `pointee`, is written for the
    /// island and read back from `changed`. A reference to a value is a reference object,
    /// whose value is read and set; one to an object is the object, which is given the
    /// fields of what comes back; one to a slice is the slice, whose elements are.
    fn lent_to_change(&self, pointee: &Type, name: &str, changed: &str, span: SpanId) -> Lent<'a> {
        let codec = || self.wire(pointee, span);
        let back = self.codec_call(codec(), CodecMethod::Decode, [self.js.ident(changed)]);
        if let Type::Slice(_) = pointee {
            let (namespace, copy) = library_member(LibraryFunction::SliceCopyFromSlice);
            return Lent {
                codec: codec(),
                value: self.js.call(
                    self.runtime_member(RuntimeValue::Vec, VecMethod::ToVec.as_str()),
                    [self.js.ident(name)],
                ),
                back: Some(self.js.expr_stmt(self.js.call(
                    self.runtime_member(namespace, copy),
                    [self.js.ident(name), back],
                ))),
            };
        }
        if self.reference_is_boxed(pointee) {
            let held = ReferenceField::Value.as_str();
            return Lent {
                codec: codec(),
                value: self.js.member(self.js.ident(name), held),
                back: Some(
                    self.js.expr_stmt(
                        self.js
                            .assign(self.js.target_member(self.js.ident(name), held), back),
                    ),
                ),
            };
        }
        Lent {
            codec: codec(),
            value: self.js.ident(name),
            back: Some(self.js.expr_stmt(self.js.call(
                self.runtime(RuntimeValue::AssignInPlace),
                [self.js.ident(name), back],
            ))),
        }
    }
}

/// An argument of a call in bytes: the codec that writes it, the value that is written, and
/// the statement that reads it back when it was lent to be changed.
struct Lent<'a> {
    codec: JsExpression<'a>,
    value: JsExpression<'a>,
    back: Option<Statement<'a>>,
}
