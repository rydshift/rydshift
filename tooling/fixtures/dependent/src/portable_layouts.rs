//! Whole layouts written by a dependency with trait objects, closures, coroutines and the types
//! an `impl Trait` stands for in their types.

use std::any::TypeId;

use fixtures_dependency::{
    borrowed_callback_pair_identity, callback_pair_identity, closure_pair_identity,
    coroutine_pair_identity, function_pair_identity, opaque_pair_identity,
};

pub fn main() {
    println!(
        "{} {}",
        callback_pair_identity::<u8>() == TypeId::of::<(u8, Box<dyn Fn() -> u8>)>(),
        callback_pair_identity::<u8>() == TypeId::of::<(u16, Box<dyn Fn() -> u8>)>()
    );
    println!(
        "{}",
        borrowed_callback_pair_identity::<u8>()
            == TypeId::of::<(u8, Box<dyn for<'value> Fn(&'value u8) -> u8>)>()
    );
    println!(
        "{}",
        function_pair_identity::<u8>() == TypeId::of::<(u8, fn(u8) -> u8)>()
    );
    println!(
        "{} {}",
        closure_pair_identity::<u8>() == closure_pair_identity::<u8>(),
        closure_pair_identity::<u8>() != closure_pair_identity::<u16>()
    );
    println!(
        "{} {}",
        coroutine_pair_identity::<u8>() == coroutine_pair_identity::<u8>(),
        coroutine_pair_identity::<u8>() != coroutine_pair_identity::<u16>()
    );
    println!(
        "{} {}",
        opaque_pair_identity::<u8>() == opaque_pair_identity::<u8>(),
        opaque_pair_identity::<u8>() != opaque_pair_identity::<u16>()
    );
}
