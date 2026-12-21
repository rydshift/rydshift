//! A reference to a strong or weak reference the program holds, which a cell holds: it borrows
//! one the island makes of the same allocation that counts nothing, as the program's own keeps
//! the allocation for as long as the borrow lasts. One is made for each type and address, and
//! made again where another allocation of that type is at the address.

use crate::__rydshift_extern_core::any::TypeId;
use crate::__rydshift_extern_core::mem::ManuallyDrop;
use crate::__rydshift_extern_std::boxed::Box;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};

/// The references made, by the type of reference and the address of its allocation's value.
static ALIASES: Mutex<BTreeMap<(TypeId, usize), usize>> = Mutex::new(BTreeMap::new());

/// The reference made of the allocation `at` is of, by `made` where none of it is: `same` says
/// whether one made before is of it, as another may be at the same address.
pub(super) fn aliased<Pointer: 'static>(
    at: usize,
    same: impl FnOnce(&Pointer) -> bool,
    made: impl FnOnce() -> Pointer,
) -> *mut Pointer {
    let key = (TypeId::of::<Pointer>(), at);
    let mut aliases = ALIASES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = aliases.get(&key) {
        let found = crate::__rydshift_extern_core::ptr::with_exposed_provenance_mut::<
            ManuallyDrop<Pointer>,
        >(*found);
        // SAFETY: each entry is a box of this type of reference, leaked below and never freed.
        if same(unsafe { &**found }) {
            return found.cast();
        }
    }
    let leaked: *mut ManuallyDrop<Pointer> = Box::into_raw(Box::new(ManuallyDrop::new(made())));
    aliases.insert(key, leaked.expose_provenance());
    leaked.cast()
}
