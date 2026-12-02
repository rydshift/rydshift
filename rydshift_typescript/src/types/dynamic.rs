//! Trait objects behind pointers and wrappers.
//!
//! A trait object is a pair: the value and its vtable. Behind a reference or a box the value is
//! the concrete one. Behind a wrapper the runtime keeps as an object of its own, a shared
//! pointer or a cell, the wrapper is the value of the pair, so that it stays the one object
//! every clone of the pointer shares. A struct of the crate whose last field is the trait object
//! is such a wrapper: the struct is the value of the pair, its last field the trait object's.

use rydshift_ir::adt::{AdtKind, Representation};
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use crate::calls::instantiate::instantiate_type;

/// How a pointer or wrapper holds what it points to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Wrapping {
    /// A reference, a box, a pin or a `ManuallyDrop`, which is the value itself at runtime.
    Transparent,
    /// A shared pointer, a cell, a lock, a guard or a struct of the crate: a runtime object
    /// that holds the value.
    Runtime,
}

impl TsCodegen<'_, '_> {
    /// The type a pointer or wrapper holds, if `ty` is one.
    fn wrapper_inner(&self, ty: &Type) -> Option<(Type, Wrapping)> {
        if let Type::Reference { pointee, .. } = ty {
            return Some((pointee.as_ref().clone(), Wrapping::Transparent));
        }
        if let Type::Adt(..) = ty {
            return self
                .unsized_field(ty)
                .map(|field| (field, Wrapping::Runtime));
        }
        let Type::Std(std_type, arguments) = ty else {
            return None;
        };
        let wrapping = if matches!(
            std_type,
            StdType::Box | StdType::Pin | StdType::ManuallyDrop | StdType::UnsafeCell
        ) {
            Wrapping::Transparent
        } else if matches!(
            std_type,
            StdType::Rc
                | StdType::Weak
                | StdType::Cell
                | StdType::RefCell
                | StdType::Ref
                | StdType::RefMut
                | StdType::Mutex
                | StdType::MutexGuard
                | StdType::RwLock
                | StdType::RwLockReadGuard
                | StdType::RwLockWriteGuard
        ) {
            Wrapping::Runtime
        } else {
            return None;
        };
        Some((arguments.first()?.clone(), wrapping))
    }

    /// The type of the last field of `ty`, a struct of the crate, where that is unsized: a trait
    /// object, a struct whose own last field is, or a `ManuallyDrop` or an `UnsafeCell` of one,
    /// which is the value itself at runtime.
    pub(crate) fn unsized_field(&self, ty: &Type) -> Option<Type> {
        let Type::Adt(symbol, arguments, _) = ty else {
            return None;
        };
        let adt = self.index.adt(*symbol)?;
        let Representation::Fields(fields) = &adt.representation else {
            return None;
        };
        if fields.kind != AdtKind::Struct {
            return None;
        }
        let last = fields.variants.first()?.fields.last()?;
        let field = instantiate_type(&last.ty, &adt.generics, arguments);
        self.unsized_tail(&field).then_some(field)
    }

    /// Whether `ty`, a struct's last field, is unsized by a trait object at its end.
    fn unsized_tail(&self, ty: &Type) -> bool {
        match ty {
            Type::TraitObject(_) => true,
            Type::Adt(..) => self.unsized_field(ty).is_some(),
            Type::Std(StdType::ManuallyDrop | StdType::UnsafeCell, arguments) => arguments
                .first()
                .is_some_and(|held| self.unsized_tail(held)),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::Host(_)
            | Type::Std(..) => false,
        }
    }

    /// The trait object at the end of the pointers and wrappers of `ty`, if any, and whether a
    /// runtime wrapper is among them.
    pub fn dyn_tail(&self, ty: &Type) -> Option<(Type, Wrapping)> {
        let mut current = ty.clone();
        let mut wrapping = Wrapping::Transparent;
        loop {
            if matches!(current, Type::TraitObject(_)) {
                return Some((current, wrapping));
            }
            let (inner, level) = self.wrapper_inner(&current)?;
            if level == Wrapping::Runtime {
                wrapping = Wrapping::Runtime;
            }
            current = inner;
        }
    }

    /// The trait object behind `ty` when a runtime wrapper holds it: a value of `ty` is then the
    /// pair of that wrapper and the vtable.
    pub fn fat_tail(&self, ty: &Type) -> Option<Type> {
        match self.dyn_tail(ty) {
            Some((object, Wrapping::Runtime)) => Some(object),
            Some((_, Wrapping::Transparent)) | None => None,
        }
    }
}
