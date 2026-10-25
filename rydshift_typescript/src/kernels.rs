//! Calls of the float functions that have a kernel: Rust's own, compiled to WebAssembly, which a
//! build with WebAssembly calls in place of the runtime's port. A build without it is told which
//! of them it calls.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::backend::Diagnostics;
use rydshift_ir::plugin::Islands;
use rydshift_ir::std_item::num::NumMethod;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::translation::listed;
use rydshift_ir::types::FloatType;

use super::TsCodegen;
use super::runtime::RuntimeValue;
use super::runtime::kernels::{has_kernel, kernel_member};

/// How a crate calls the float functions that have a kernel.
pub(super) struct KernelUse {
    islands: Islands,
    /// Each such function a crate without WebAssembly calls, as Rust names it.
    ported: RefCell<BTreeSet<String>>,
    /// Where the first of them is called.
    first: Cell<Option<SpanId>>,
}

impl KernelUse {
    pub(super) fn new(islands: Islands) -> Self {
        KernelUse {
            islands,
            ported: RefCell::default(),
            first: Cell::new(None),
        }
    }

    /// Tells a crate without WebAssembly that the float functions it calls with a kernel would
    /// run faster with it, at the first call.
    pub(super) fn note_ported(&self, diagnostics: &dyn Diagnostics) {
        let Some(first) = self.first.get() else {
            return;
        };
        let ported = self.ported.borrow();
        let names: Vec<&str> = ported.iter().map(String::as_str).collect();
        let verb = if names.len() == 1 { "runs" } else { "run" };
        diagnostics.note(
            first,
            format!(
                "{} {verb} faster as Rust's own code compiled to WebAssembly: a build with it (`islands = true`, or `--islands`) calls that in place of the TypeScript port",
                listed(&names)
            ),
        );
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The kernel that is `method` of `float`, where the build has WebAssembly and there is one.
    pub(super) fn kernel(
        &self,
        float: FloatType,
        method: NumMethod,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        if !has_kernel(float, method) {
            return None;
        }
        match self.kernels.islands {
            Islands::Enabled => {
                Some(self.runtime_member(RuntimeValue::Kernels, &kernel_member(float, method)))
            }
            Islands::Disabled => {
                self.kernels.ported.borrow_mut().insert(format!(
                    "{}::{}",
                    float.name(),
                    method.name()
                ));
                if self.kernels.first.get().is_none() {
                    self.kernels.first.set(Some(span));
                }
                None
            }
        }
    }
}
