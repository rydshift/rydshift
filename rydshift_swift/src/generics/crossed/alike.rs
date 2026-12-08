//! A type whose Swift form holds no closure the callee takes as a function: an iterator or a future
//! of the runtime's is written by what it yields or gives, whatever closure it holds. Swift writes
//! it alike on both sides of a call, so it crosses as itself.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{CallerTracking, Captures, Cloning, Ty, Type, Tys};

use super::Instantiation;
use crate::SwiftCodegen;
use crate::types::substituted::substituted;

impl SwiftCodegen<'_> {
    /// Whether Swift writes `declared` alike whatever closure the call instantiates each type
    /// parameter the callee takes as a function at: a function, a closure that owns a value with
    /// a destructor, or one that tracks its caller, each of the parameter's signature.
    pub(super) fn written_alike(
        &self,
        declared: &Type,
        instantiation: &Instantiation,
        span: SpanId,
    ) -> bool {
        let written = |captures: Captures, caller: CallerTracking| {
            let arguments: Vec<Type> = instantiation
                .params
                .iter()
                .zip(&instantiation.arguments)
                .map(|(param, argument)| {
                    match instantiation
                        .erased
                        .iter()
                        .find(|erased| erased.param == param.id)
                    {
                        Some(erased) => Type::Function {
                            params: erased.params.clone(),
                            output: Ty::new(erased.output.clone()),
                            captures: captures.clone(),
                            cloning: Cloning::Shares,
                            caller,
                        },
                        None => argument.clone(),
                    }
                })
                .collect();
            self.swift_type(
                &substituted(declared, &instantiation.params, &arguments),
                Some(span),
            )
        };
        let function = written(Captures::None, CallerTracking::Own);
        function.is_some()
            && function
                == written(
                    Captures::Owned(Tys::new(vec![Type::Std(
                        StdType::String,
                        Tys::new(Vec::new()),
                    )])),
                    CallerTracking::Own,
                )
            && function == written(Captures::None, CallerTracking::Tracked)
    }
}
