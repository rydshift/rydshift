//! The runtime's `Kernels`, imported from its `kernels` entry: Rust's own float functions for
//! those the runtime's port computes slowest, compiled to WebAssembly. A build with WebAssembly
//! calls them in place of the port, which gives the same results.

use rydshift_ir::std_item::num::NumMethod;
use rydshift_ir::types::FloatType;

use super::methods::member_case;

/// The entry of the runtime's package `Kernels` is imported from, after its specifier.
pub const KERNELS_ENTRY: &str = "kernels";

/// Whether `method` of `float` has a kernel.
pub fn has_kernel(float: FloatType, method: NumMethod) -> bool {
    match float {
        FloatType::F64 => matches!(method, NumMethod::Exp2 | NumMethod::MulAdd),
        FloatType::F32 => matches!(
            method,
            NumMethod::Acos
                | NumMethod::Atan
                | NumMethod::Atan2
                | NumMethod::Sinh
                | NumMethod::Cosh
                | NumMethod::Tanh
                | NumMethod::Asinh
                | NumMethod::Atanh
                | NumMethod::Exp
                | NumMethod::ExpMinusOne
                | NumMethod::LnOnePlus
                | NumMethod::Log
                | NumMethod::Log2
                | NumMethod::Log10
                | NumMethod::Powf
        ),
    }
}

/// The member of `Kernels` that is `method` of `float`: its type, then the port's name for it
/// (`f32Powf`, `f32ExpM1`).
pub fn kernel_member(float: FloatType, method: NumMethod) -> String {
    let name = member_case(method.name());
    let mut characters = name.chars();
    let capitalized: String = characters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(characters)
        .collect();
    format!("{}{capitalized}", float.name())
}
