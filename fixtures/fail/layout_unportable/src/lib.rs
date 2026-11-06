// A function of a dependency that names a type built from its parameters is handed that type's
// layout whole by its callers, as its identity is no function of its parts': they rebuild the
// type from what the dependency's session wrote of it. A trait object cannot be rebuilt in
// another crate's session.

pub fn identity() -> std::any::TypeId {
    sorter::pair_identity::<u8>() //~ ERROR rydshift: what this calls is handed whole the layout of a type with `dyn std::ops::Fn() -> u8` in it, which a crate that calls it cannot rebuild to hand on
}
