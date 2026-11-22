//! The Swift type the callee holds a value of a type of its own as, where the caller holds it
//! otherwise.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use super::adapters::stepped_range;
use super::{CROSSING, ERASED_UNBOUND, Instantiation, owns_owning};
use crate::SwiftCodegen;
use crate::generics::callables::ErasedAs;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The Swift type the callee holds a value of `declared`, a type of its own, as.
    pub(in crate::generics) fn callee_type(
        &self,
        declared: &Type,
        instantiation: &Instantiation,
        span: SpanId,
    ) -> Option<SwiftType> {
        if !self.held_otherwise(declared, instantiation) {
            return self.swift_type(&instantiation.instantiated(declared), Some(span));
        }
        let each = |parts: &[Type]| -> Option<Vec<SwiftType>> {
            parts
                .iter()
                .map(|part| self.callee_type(part, instantiation, span))
                .collect()
        };
        match declared {
            // An `AssertUnwindSafe` of a callable, as the callee calls it.
            Type::Parameter(_)
                if let Some(function) = instantiation.asserted_callable(declared) =>
            {
                let Some((params, output)) = self.called_signature(&function) else {
                    self.error(
                        span,
                        "rydshift: an asserted callable without a callable signature",
                    );
                    return None;
                };
                self.located_owning_type(&params, &output, span)
            }
            Type::Parameter(param) => {
                let Some(erased) = instantiation
                    .erased
                    .iter()
                    .find(|erased| erased.param == *param)
                else {
                    self.error(span, ERASED_UNBOUND);
                    return None;
                };
                let mut parts = each(&erased.params)?;
                parts.push(Runtime::Location.ty(Vec::new()));
                parts.push(Runtime::Location.ty(Vec::new()));
                let output = self.callee_type(&erased.output, instantiation, span)?;
                match erased.held {
                    ErasedAs::Owning => {
                        parts.push(output);
                        Some(Runtime::Owning.ty(parts))
                    }
                    ErasedAs::Function => Some(SwiftType::Function {
                        params: parts,
                        throws: Some(Box::new(crate::runtime::thrown::panic_type())),
                        output: Box::new(output),
                    }),
                }
            }
            Type::Function {
                params,
                output,
                caller,
                ..
            } => {
                let mut parts = each(params)?;
                if caller.tracks() {
                    parts.push(Runtime::Location.ty(Vec::new()));
                    parts.push(Runtime::Location.ty(Vec::new()));
                }
                let output = self.callee_type(output, instantiation, span)?;
                if self.callee_owning(declared, instantiation) {
                    parts.push(output);
                    Some(Runtime::Owning.ty(parts))
                } else {
                    Some(SwiftType::Function {
                        params: parts,
                        throws: Some(Box::new(crate::runtime::thrown::panic_type())),
                        output: Box::new(output),
                    })
                }
            }
            // A range of what the runtime steps, which the callee holds as its ends.
            Type::Std(StdType::Range | StdType::RangeInclusive | StdType::RangeFrom, _)
                if let Some((kind, bound)) = stepped_range(declared, instantiation) =>
            {
                Some(kind.valued().ty(vec![self.swift_type(&bound, Some(span))?]))
            }
            Type::Tuple(parts) if parts.len() == 1 => Some(Runtime::Tuple1.ty(each(parts)?)),
            Type::Tuple(parts) => Some(SwiftType::Tuple(each(parts)?)),
            // A `MaybeUninit` holds its value once one is written into it.
            Type::Std(StdType::Option | StdType::MaybeUninit, parts) => Some(SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: each(parts.get(..1).unwrap_or_default())?,
            }),
            Type::Std(StdType::Result | StdType::ControlFlow, parts) => {
                Some(Runtime::RustResult.ty(each(parts)?))
            }
            Type::Std(StdType::Poll, parts) => {
                Some(Runtime::Poll.ty(each(parts.get(..1).unwrap_or_default())?))
            }
            Type::Std(StdType::Bound, parts) => Some(Runtime::Bound.ty(each(parts)?)),
            Type::Std(StdType::LazyCell | StdType::LazyLock, parts) => {
                Some(Runtime::LazyCell.ty(each(parts.get(..1).unwrap_or_default())?))
            }
            Type::Std(..) if let Some(class) = self.iterator_class(declared) => {
                Some(class.runtime.ty(each(&class.parts)?))
            }
            Type::Std(StdType::Vec, parts) => Some(Runtime::Vec.ty(each(parts)?)),
            Type::Std(StdType::VecDeque, parts) => Some(Runtime::VecDeque.ty(each(parts)?)),
            Type::Std(StdType::HashMap, parts) => Some(Runtime::HashMap.ty(each(parts)?)),
            Type::Std(StdType::Rc, parts) => Some(Runtime::Rc.ty(each(parts)?)),
            Type::Std(StdType::Weak, parts) => Some(Runtime::Weak.ty(each(parts)?)),
            Type::Std(StdType::Cell, parts) => Some(Runtime::Cell.ty(each(parts)?)),
            Type::Std(StdType::RefCell, parts) => Some(Runtime::RefCell.ty(each(parts)?)),
            Type::Std(StdType::Mutex, parts) => Some(Runtime::Mutex.ty(each(parts)?)),
            Type::Std(StdType::RwLock, parts) => Some(Runtime::RwLock.ty(each(parts)?)),
            Type::Std(StdType::Pin | StdType::ManuallyDrop | StdType::UnsafeCell, parts)
                if let Some(held) = parts.first() =>
            {
                self.callee_type(held, instantiation, span)
            }
            Type::Std(StdType::Box, parts)
                if parts
                    .first()
                    .is_some_and(|held| self.callable_signature(held).is_none()) =>
            {
                Some(Runtime::Box.ty(each(parts.get(..1).unwrap_or_default())?))
            }
            Type::Std(StdType::Reverse, parts) => Some(Runtime::Reverse.ty(each(parts)?)),
            Type::Std(StdType::AssertUnwindSafe, parts)
                if !crate::types::erased_assertion(declared) =>
            {
                Some(Runtime::AssertUnwindSafe.ty(each(parts)?))
            }
            Type::Std(StdType::OnceCell | StdType::OnceLock, parts) => {
                Some(Runtime::OnceCell.ty(each(parts)?))
            }
            Type::Std(StdType::LinkedList, parts) => Some(Runtime::LinkedList.ty(each(parts)?)),
            // A `Cow` borrows what its first argument is, and owns what its second is.
            Type::Std(StdType::Cow, parts) if let [borrowed, owned] = parts.as_slice() => {
                let lent = Type::Reference {
                    mutable: false,
                    pointee: Box::new(borrowed.clone()),
                };
                Some(Runtime::Cow.ty(vec![
                    self.callee_type(&lent, instantiation, span)?,
                    self.callee_type(owned, instantiation, span)?,
                ]))
            }
            Type::Std(StdType::BTreeMap, parts) => Some(Runtime::BTreeMap.ty(each(parts)?)),
            Type::Slice(element) => Some(SwiftType::Named {
                path: vec!["Swift".to_owned(), "ArraySlice".to_owned()],
                arguments: vec![self.callee_type(element, instantiation, span)?],
            }),
            Type::Reference {
                mutable: true,
                pointee,
            } if let Type::Slice(element) = &**pointee => {
                Some(Runtime::MutSlice.ty(vec![self.callee_type(element, instantiation, span)?]))
            }
            Type::Array { element, .. } => Some(SwiftType::Named {
                path: vec!["Swift".to_owned(), "Array".to_owned()],
                arguments: vec![self.callee_type(element, instantiation, span)?],
            }),
            Type::Reference {
                mutable: false,
                pointee,
            } => self.callee_type(pointee, instantiation, span),
            Type::Reference {
                mutable: true,
                pointee,
            } => Some(Runtime::MutRef.ty(vec![self.callee_type(pointee, instantiation, span)?])),
            Type::Adt(symbol, parts, _) => {
                let Some(path) = self.context.index.type_path(self.context.krate, declared) else {
                    self.error(
                        span,
                        "rydshift: a type of the crate's the Swift back end cannot name",
                    );
                    return None;
                };
                let Some(adt) = self.context.index.adt(*symbol) else {
                    self.error(
                        span,
                        "rydshift: a type of the crate's the Swift back end cannot find",
                    );
                    return None;
                };
                let type_count = adt.type_argument_count();
                let mut arguments = Vec::new();
                for (param, part) in
                    crate::generics::type_params(&adt.generics).zip(parts.iter().take(type_count))
                {
                    if !crate::generics::callables::erased_by(param, adt.generics.bounds.iter()) {
                        arguments.push(self.callee_type(part, instantiation, span)?);
                    }
                }
                for part in parts.iter().skip(type_count) {
                    arguments.push(self.callee_type(part, instantiation, span)?);
                }
                Some(SwiftType::Named { path, arguments })
            }
            // What Swift writes alike on both sides is the caller's.
            Type::Std(..) | Type::Projection { .. } | Type::TraitObject(_)
                if self.written_alike(declared, instantiation, span) =>
            {
                self.swift_type(&instantiation.instantiated(declared), Some(span))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Std(..)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => self.unsupported(Some(span), CROSSING),
        }
    }

    /// Whether the callee holds a function value of `declared`, a type of its own, as `Owning`:
    /// a parameter it takes as one, or a closure that owns a value of one or that the caller
    /// holds as one.
    pub(super) fn callee_owning(&self, declared: &Type, instantiation: &Instantiation) -> bool {
        let owns = match declared {
            Type::Function {
                captures: Captures::Owned(held),
                ..
            } => held
                .iter()
                .any(|part| owns_owning(part, &instantiation.owning)),
            Type::Parameter(param) => return instantiation.owning.contains(param),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Function { .. }
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => false,
        };
        owns || self.is_owning(&instantiation.instantiated(declared))
    }
}
