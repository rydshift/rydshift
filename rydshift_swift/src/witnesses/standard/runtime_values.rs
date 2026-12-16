use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::Witnessed;
use crate::SwiftCodegen;
use crate::runtime::{LayoutName, Runtime, Wakers};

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
                    Some(member(Runtime::Wakers(Wakers::Waker)))
                }
                Witnessed::Format(_)
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            // A local waker clones as the waker it is, and writes its own name.
            RuntimeValueKind::LocalWaker => match witnessed {
                Witnessed::Clone => Some(member(Runtime::Wakers(Wakers::Waker))),
                Witnessed::Format(FmtTrait::Debug) => Some(
                    Runtime::Wakers(Wakers::Waker)
                        .ty(Vec::new())
                        .member("LocalDebug", Vec::new()),
                ),
                Witnessed::Format(_)
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            RuntimeValueKind::RawWaker => match witnessed {
                Witnessed::PartialEq | Witnessed::Format(FmtTrait::Debug) => {
                    Some(member(Runtime::Wakers(Wakers::RawWaker)))
                }
                Witnessed::Format(_)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            RuntimeValueKind::RawWakerVTable => match witnessed {
                Witnessed::Clone | Witnessed::Copy => {
                    Some(copied(Runtime::Wakers(Wakers::RawWakerVTable)))
                }
                Witnessed::PartialEq | Witnessed::Format(FmtTrait::Debug) => {
                    Some(member(Runtime::Wakers(Wakers::RawWakerVTable)))
                }
                Witnessed::Format(_)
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
            RuntimeValueKind::Layout => match witnessed {
                Witnessed::Clone | Witnessed::Copy => {
                    Some(copied(Runtime::Layout(LayoutName::RustLayout)))
                }
                Witnessed::Format(FmtTrait::Debug) | Witnessed::PartialEq | Witnessed::Hash => {
                    Some(member(Runtime::Layout(LayoutName::RustLayout)))
                }
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hasher => absent(),
            },
            RuntimeValueKind::LayoutError => match witnessed {
                Witnessed::Clone | Witnessed::Copy => {
                    Some(Runtime::Copied.ty(vec![crate::swift::Type::unit()]))
                }
                Witnessed::Format(FmtTrait::Debug | FmtTrait::Display) | Witnessed::PartialEq => {
                    Some(member(Runtime::Layout(LayoutName::LayoutError)))
                }
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            RuntimeValueKind::ContextBuilder => match witnessed {
                Witnessed::Format(FmtTrait::Debug) => Some(member(Runtime::ContextBuilder)),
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
    LocalWaker,
    RawWaker,
    RawWakerVTable,
    Context,
    ContextBuilder,
    Layout,
    LayoutError,
}

impl RuntimeValueKind {
    /// The value of the runtime's `ty` is, where it is one.
    pub(super) fn of(ty: &Type) -> Option<Self> {
        let Type::Std(std_type, _) = ty else {
            return None;
        };
        if *std_type == StdType::FmtArguments {
            Some(Self::Arguments)
        } else if *std_type == StdType::PanicLocation {
            Some(Self::Location)
        } else if *std_type == StdType::Waker {
            Some(Self::Waker)
        } else if *std_type == StdType::LocalWaker {
            Some(Self::LocalWaker)
        } else if *std_type == StdType::RawWaker {
            Some(Self::RawWaker)
        } else if *std_type == StdType::RawWakerVTable {
            Some(Self::RawWakerVTable)
        } else if *std_type == StdType::Context {
            Some(Self::Context)
        } else if *std_type == StdType::ContextBuilder {
            Some(Self::ContextBuilder)
        } else if *std_type == StdType::Layout {
            Some(Self::Layout)
        } else if *std_type == StdType::LayoutError {
            Some(Self::LayoutError)
        } else {
            None
        }
    }
}
