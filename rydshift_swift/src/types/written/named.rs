//! The Swift types of the crate's own types and of generic parameters, by the names they are
//! declared with.

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::parameter;

impl SwiftCodegen<'_> {
    /// The Swift type of `ty`, the crate's type `symbol` of `arguments`: its path, of the
    /// arguments of the parameters a closure's bound does not erase.
    pub(super) fn adt_type(
        &self,
        ty: &Type,
        symbol: SymbolId,
        arguments: &[Type],
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let Some(path) = self.context.index.type_path(self.context.krate, ty) else {
            self.error_at(
                span,
                "rydshift: a type of the crate's the Swift back end cannot name",
            );
            return None;
        };
        let Some(adt) = self.context.index.adt(symbol) else {
            self.error_at(
                span,
                "rydshift: a type of the crate's the Swift back end cannot find",
            );
            return None;
        };
        let type_count = adt.type_argument_count();
        let mut swift_arguments = Vec::new();
        for (param, argument) in
            crate::generics::type_params(&adt.generics).zip(arguments.iter().take(type_count))
        {
            if !crate::generics::callables::erased_by(param, adt.generics.bounds.iter()) {
                swift_arguments.push(self.swift_type(argument, span)?);
            }
        }
        for argument in arguments.iter().skip(type_count) {
            swift_arguments.push(self.swift_type(argument, span)?);
        }
        Some(SwiftType::Named {
            path,
            arguments: swift_arguments,
        })
    }

    /// The Swift type of the generic parameter `id`: the flow a `try_fold` being written steps
    /// with, the function type a closure's bound spells, or the parameter's own name.
    pub(super) fn parameter_type(
        &self,
        id: &GenericParamId,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let try_fold = self.try_fold.borrow().clone();
        if let Some((result, accumulated)) = try_fold
            && result == *id
        {
            return Some(Runtime::Flow.ty(vec![
                self.swift_type(&accumulated, span)?,
                SwiftType::Named {
                    path: vec![parameter(id)],
                    arguments: Vec::new(),
                },
            ]));
        }
        let erased = self
            .erased
            .borrow()
            .iter()
            .find(|erased| erased.param == *id)
            .cloned();
        Some(match erased {
            Some(erased) => self.erased_type(&erased, span)?,
            None => SwiftType::Named {
                path: vec![self.parameter_name(id)],
                arguments: Vec::new(),
            },
        })
    }
}
