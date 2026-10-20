// A function of a dependency that sorts values of a type built from its parameters is handed
// that type's layout by its callers, which rebuild the type from what the dependency's session
// wrote of it. A trait object cannot be rebuilt in another crate's session.

pub fn callbacks() -> usize {
    let first: Box<dyn Fn() -> u8> = Box::new(|| 1);
    let second: Box<dyn Fn() -> u8> = Box::new(|| 2);
    sorter::by_key(vec![(2, first), (1, second)]).len() //~ ERROR rydshift: what this calls sorts values of a type with `dyn std::ops::Fn() -> u8` in it, which a crate that calls it cannot rebuild
}
