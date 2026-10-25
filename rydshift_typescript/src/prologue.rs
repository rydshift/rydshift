//! What every module tells the runtime of its program first: the runtime is the program's, and
//! any module of it may be the first one loaded.

use oxc_ast::ast::Statement;
use rydshift_ir::translation::Panics;

use super::TsCodegen;
use super::runtime::RuntimeValue;
use crate::decisions::Strings;

impl<'a> TsCodegen<'_, 'a> {
    /// The calls that set what the program decides away from the runtime's defaults: that a
    /// panic ends the process where it is, and that text is measured in UTF-16 code units.
    pub(super) fn prologue(&self) -> Vec<Statement<'a>> {
        let panics = match self.krate.program.panics {
            Panics::Throw => None,
            Panics::Abort => Some(RuntimeValue::AbortOnPanic),
            Panics::ImmediateAbort => Some(RuntimeValue::AbortImmediatelyOnPanic),
        };
        let strings = match self.program.strings {
            Strings::Utf8 => None,
            Strings::Utf16 => Some(RuntimeValue::MeasureInUtf16),
        };
        panics
            .into_iter()
            .chain(strings)
            .map(|setting| {
                self.js
                    .expr_stmt(self.js.call(self.runtime(setting), Vec::new()))
            })
            .collect()
    }
}
