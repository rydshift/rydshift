//! What every module tells the runtime of its program first: the runtime is the program's, and
//! any module of it may be the first one loaded.

use oxc_ast::ast::Statement;
use rydshift_ir::translation::Panics;
use rydshift_ir::{ErrorPlatform, TargetFamily};

use super::TsCodegen;
use super::runtime::RuntimeValue;
use crate::decisions::Strings;

impl<'a> TsCodegen<'_, 'a> {
    /// The calls that set what the program decides away from the runtime's defaults: that a
    /// panic ends the process where it is, that text is measured in UTF-16 code units, and whose
    /// C library the errors of the operating system are numbered and told as, which is the
    /// target's the program is compiled for rather than the machine's it runs on.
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
        let errors = match self.krate.target_family {
            TargetFamily::Unix(ErrorPlatform::Linux) => Some(RuntimeValue::ErrorsOfLinux),
            TargetFamily::Unix(ErrorPlatform::Darwin) => Some(RuntimeValue::ErrorsOfDarwin),
            TargetFamily::Unix(ErrorPlatform::Other) | TargetFamily::Other => None,
        };
        panics
            .into_iter()
            .chain(strings)
            .chain(errors)
            .map(|setting| {
                self.js
                    .expr_stmt(self.js.call(self.runtime(setting), Vec::new()))
            })
            .collect()
    }
}
