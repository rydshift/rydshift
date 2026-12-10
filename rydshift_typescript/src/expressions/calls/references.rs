//! What a caller keeps of the mutable references generic code hands back.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use crate::index_number;

impl<'a> TsCodegen<'_, 'a> {
    /// `called`, what a function declaring `declared` gives back, as this caller keeps it at
    /// `output`. Generic code hands back whatever reference it holds, alone or in a tuple, and
    /// this caller keeps a value of the type it chose as a `Ref` or as the object itself, and
    /// takes the one it keeps.
    pub(super) fn adapted_references(
        &self,
        called: JsExpression<'a>,
        declared: &Type,
        output: &Type,
    ) -> JsExpression<'a> {
        if let Some(adapter) = self.reference_adapter(declared, output) {
            return self.js.call(self.runtime(adapter), [called]);
        }
        let (Type::Tuple(declared), Type::Tuple(kept)) = (declared, output) else {
            return called;
        };
        let adapters: Vec<_> = declared
            .iter()
            .zip(kept)
            .map(|(declared, kept)| self.reference_adapter(declared, kept))
            .collect();
        if declared.len() != kept.len() || adapters.iter().all(Option::is_none) {
            return called;
        }
        // The tuple rebuilt with each reference it holds taken as kept, by a function called
        // in place, so that it is given back where the call stands.
        let pair = self.temp("given");
        let elements = adapters.into_iter().enumerate().map(|(index, adapter)| {
            let element = self
                .js
                .index(self.js.ident(&pair), self.js.number(index_number(index)));
            match adapter {
                Some(adapter) => self.js.call(self.runtime(adapter), [element]),
                None => element,
            }
        });
        let rebuilt = self.js.array(elements);
        let taking = self.js.arrow(
            vec![JsParam {
                name: pair,
                ty: None,
                optional: false,
            }],
            Some(self.compile_type(output)),
            vec![self.js.ret(Some(rebuilt))],
        );
        self.js.call(taking, [called])
    }

    /// The runtime function that takes a reference generic code gives as `declared` as this
    /// caller keeps it at `output`, where the two differ.
    fn reference_adapter(&self, declared: &Type, output: &Type) -> Option<RuntimeValue> {
        if !self.generic_reference(declared) {
            return None;
        }
        match output {
            Type::Reference {
                mutable: true,
                pointee,
            } if !matches!(
                pointee.as_ref(),
                Type::Parameter(_) | Type::Projection { .. }
            ) =>
            {
                if self.reference_is_boxed(pointee) {
                    Some(RuntimeValue::AsRef)
                } else if matches!(
                    pointee.peel_references(),
                    Type::Std(
                        StdType::Ref
                            | StdType::RefMut
                            | StdType::MutexGuard
                            | StdType::RwLockReadGuard
                            | StdType::RwLockWriteGuard
                            | StdType::PeekMut,
                        _
                    )
                ) {
                    None
                } else {
                    Some(RuntimeValue::Deref)
                }
            }
            Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => None,
        }
    }
}
