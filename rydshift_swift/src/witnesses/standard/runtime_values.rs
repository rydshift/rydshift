use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;

use super::super::Witnessed;
use crate::SwiftCodegen;
use crate::runtime::Runtime;

impl SwiftCodegen<'_> {
    pub(super) fn runtime_value_witness(
        &self,
        standard: RuntimeValueKind,
        witnessed: Witnessed,
        span: SpanId,
    ) -> Option<crate::swift::Type> {
        let absent = || {
            self.error(
                span,
                "rydshift: rustc selected a standard witness for a trait the type does not implement",
            );
            None
        };
        let copied = |runtime: Runtime| Runtime::Copied.ty(vec![runtime.ty(Vec::new())]);
        let member = |runtime: Runtime| runtime.ty(Vec::new()).member(witnessed.name(), Vec::new());
        match standard {
            RuntimeValueKind::Arguments => match witnessed {
                Witnessed::Clone | Witnessed::Copy => Some(copied(Runtime::Arguments)),
                Witnessed::Format(FmtTrait::Debug | FmtTrait::Display) => {
                    Some(member(Runtime::Arguments))
                }
                Witnessed::Format(_)
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            RuntimeValueKind::Location => match witnessed {
                Witnessed::Clone | Witnessed::Copy => Some(copied(Runtime::Location)),
                Witnessed::Format(FmtTrait::Debug | FmtTrait::Display) => {
                    Some(member(Runtime::Location))
                }
                Witnessed::Format(_)
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            RuntimeValueKind::Waker => match witnessed {
                Witnessed::Clone | Witnessed::Format(FmtTrait::Debug) => {
                    Some(member(Runtime::Waker))
                }
                Witnessed::Format(_)
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            RuntimeValueKind::Context => match witnessed {
                Witnessed::Format(FmtTrait::Debug) => Some(member(Runtime::Context)),
                Witnessed::Format(_)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum RuntimeValueKind {
    Arguments,
    Location,
    Waker,
    Context,
}
