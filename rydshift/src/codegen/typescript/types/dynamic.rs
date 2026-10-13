//! Trait objects behind pointers and wrappers.
//!
//! A trait object is a pair: the value and its vtable. Behind a reference or a box the value is
//! the concrete one. Behind a wrapper the runtime keeps as an object of its own, a shared
//! pointer or a cell, the wrapper is the value of the pair, so that it stays the one object
//! every clone of the pointer shares.

use crate::ir::std_item::StdType;
use crate::ir::types::Type;

/// How a pointer or wrapper holds what it points to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Wrapping {
    /// A reference, a box or a pin, which is the value itself at runtime.
    Transparent,
    /// A shared pointer, a cell, a lock or a guard: a runtime object that holds the value.
    Runtime,
}

/// The type a pointer or wrapper holds, if `ty` is one.
fn wrapper_inner(ty: &Type) -> Option<(&Type, Wrapping)> {
    if let Type::Reference { pointee, .. } = ty {
        return Some((pointee, Wrapping::Transparent));
    }
    let Type::Std(std_type, arguments) = ty else {
        return None;
    };
    let wrapping = if matches!(std_type, StdType::Box | StdType::Pin) {
        Wrapping::Transparent
    } else if matches!(
        std_type,
        StdType::Rc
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
    Some((arguments.first()?, wrapping))
}

/// The trait object at the end of the pointers and wrappers of `ty`, if any, and whether a
/// runtime wrapper is among them.
pub fn dyn_tail(ty: &Type) -> Option<(&Type, Wrapping)> {
    let mut current = ty;
    let mut wrapping = Wrapping::Transparent;
    loop {
        if matches!(current, Type::TraitObject(_)) {
            return Some((current, wrapping));
        }
        let (inner, level) = wrapper_inner(current)?;
        if level == Wrapping::Runtime {
            wrapping = Wrapping::Runtime;
        }
        current = inner;
    }
}

/// The trait object behind `ty` when a runtime wrapper holds it: a value of `ty` is then the
/// pair of that wrapper and the vtable.
pub fn fat_tail(ty: &Type) -> Option<&Type> {
    match dyn_tail(ty) {
        Some((object, Wrapping::Runtime)) => Some(object),
        Some((_, Wrapping::Transparent)) | None => None,
    }
}
