use std::any::TypeId;

/// The identity of a pair of a key and a callback. A type's identity is no function of its
/// parts', so callers hand it whole, and the pair holds a trait object.
pub fn pair_identity<T: 'static>() -> TypeId {
    TypeId::of::<(T, Box<dyn Fn() -> u8>)>()
}
