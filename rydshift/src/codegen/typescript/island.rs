//! An island function as generated code has it: a function that hands its arguments to an
//! export of the crate's island and reads the answer. The island is loaded by a module of
//! its own, which every module with such a function imports it from.

use oxc_ast::ast::Expression as JsExpression;

use super::TsCodegen;
use super::js::{Function as JsFunction, Param as JsParam};
use super::names::value_case;
use super::paths::{island_file_name, island_loader_file};
use super::runtime::island::{CodecMethod, ISLAND_BINDING, IslandMember, codec};
use super::runtime::{RUNTIME_MODULE, RuntimeValue, ScalarMethod};
use crate::codegen::traits::{Codegen, OutputFile};
use crate::ir::Crate;
use crate::ir::island::{Island, Scalar};
use crate::ir::item::{Code, Function, Item};
use crate::ir::symbol::SpanId;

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

    /// `Island.<codec>.<method>(value)`.
    fn island_codec(
        &self,
        scalar: Scalar,
        method: CodecMethod,
        value: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(name) = codec(scalar) else {
            return self.rejected(
                span,
                format!(
                    "rydshift: a `{}` was selected to cross to an island, where it is not one value",
                    scalar.rust_name()
                ),
            );
        };
        let codec = self.runtime_member(RuntimeValue::Island, name);
        self.js
            .call(self.js.member(codec, method.as_str()), [value])
    }

    /// The function generated for one that is reached through an export of the island.
    pub(super) fn island_binding(&self, function: &Function, island: &Island) -> JsFunction<'a> {
        let span = self
            .krate
            .symbols
            .get(function.symbol)
            .map_or(SpanId(0), |symbol| symbol.span);
        let mut params = Vec::new();
        let mut checks = Vec::new();
        let mut arguments = vec![self.island_instance(), self.js.string(&island.export)];
        for param in &island.signature.params {
            let name = self.names.borrow_mut().fresh(&value_case(&param.name));
            // What code outside the crate hands in is checked here, as a function with a body
            // checks it: the island would take anything for a number.
            if function.reachable
                && let Some(namespace) = Self::boundary_namespace(&param.scalar.ty())
            {
                let expect = self.runtime_member(namespace, ScalarMethod::Expect.as_str());
                checks.push(
                    self.js
                        .expr_stmt(self.js.call(expect, [self.js.ident(&name)])),
                );
            }
            arguments.push(self.island_codec(
                param.scalar,
                CodecMethod::Lower,
                self.js.ident(&name),
                span,
            ));
            params.push(JsParam {
                name,
                ty: Some(self.compile_type(&param.scalar.ty())),
                optional: false,
            });
        }
        let called = self.js.call(
            self.runtime_member(RuntimeValue::Island, IslandMember::Call.as_str()),
            arguments,
        );
        checks.push(match island.signature.output {
            Some(scalar) => self.js.ret(Some(self.island_codec(
                scalar,
                CodecMethod::Lift,
                called,
                span,
            ))),
            None => self.js.expr_stmt(called),
        });
        JsFunction {
            type_params: Vec::new(),
            params,
            return_type: self.compile_type(&function.output),
            body: checks,
        }
    }
}
