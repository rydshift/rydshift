//! An island function as generated code has it: a function that hands its arguments to an
//! export of the crate's island and reads the answer. The island is loaded by a module of
//! its own, which every module with such a function imports it from.

mod wire;

use oxc_ast::ast::{Expression as JsExpression, Statement};

use super::TsCodegen;
use super::js::{Function as JsFunction, Param as JsParam};
use super::names::value_case;
use super::paths::{island_file_name, island_loader_file};
use super::runtime::island::{CodecMethod, ISLAND_BINDING, IslandMember};
use super::runtime::{RUNTIME_MODULE, RuntimeValue, ScalarMethod};
use crate::codegen::traits::{Codegen, OutputFile};
use crate::ir::Crate;
use crate::ir::island::{Convention, Island, Scalar};
use crate::ir::item::{Code, Function, Item};
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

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
/// module, and is there before anything that imports the module runs.
pub(super) fn island_loader(krate: &Crate) -> OutputFile {
    let namespace = RuntimeValue::Island.as_str();
    OutputFile {
        path: island_loader_file(krate),
        code: format!(
            "import {{ {namespace} }} from \"{RUNTIME_MODULE}\";\n\nexport const {ISLAND_BINDING} = await {namespace}.{load}(new URL(\"./{file}\", import.meta.url));\n",
            load = IslandMember::Load.as_str(),
            file = island_file_name(krate),
        ),
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The crate's island, under the name this module imports it by.
    fn island_instance(&self) -> JsExpression<'a> {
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
            .map(|(param, bound)| (&param.ty, self.js.ident(&bound.name)));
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
        arguments: impl Iterator<Item = (&'call Type, JsExpression<'a>)>,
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
        lowered.extend(
            arguments.map(|(ty, value)| self.codec_call(direct(ty), CodecMethod::Lower, [value])),
        );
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
    /// type, and the answer is read with the codec of the function's.
    fn bytes_call<'call>(
        &self,
        function: &Function,
        island: &Island,
        arguments: impl Iterator<Item = (&'call Type, JsExpression<'a>)>,
        span: SpanId,
        body: &mut Vec<Statement<'a>>,
    ) {
        let member =
            |member: IslandMember| self.runtime_member(RuntimeValue::Island, member.as_str());
        let call = self.names.borrow_mut().fresh("call");
        let answer = self.names.borrow_mut().fresh("answer");
        body.push(self.js.let_decl(
            &call,
            None,
            Some(self.js.call(member(IslandMember::Begin), [])),
            true,
        ));
        for (ty, value) in arguments {
            body.push(self.js.expr_stmt(self.codec_call(
                self.wire(ty, span),
                CodecMethod::Encode,
                [self.js.ident(&call), value],
            )));
        }
        let sent = self.js.call(
            member(IslandMember::Send),
            [
                self.island_instance(),
                self.js.string(&island.export),
                self.js.ident(&call),
            ],
        );
        body.push(self.js.let_decl(&answer, None, Some(sent), true));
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
}
