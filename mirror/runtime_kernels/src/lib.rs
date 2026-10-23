//! The float functions the runtime's TypeScript port of `libm` computes slowest, as Rust's own
//! standard library computes them, for `@rydshift/mirror/kernels`: a program built with
//! WebAssembly calls these in place of the port, which gives the same results bit for bit.
//! `pixi run build:kernels` compiles it for `wasm32-unknown-unknown` beside the runtime.

macro_rules! unary {
    ($($name:ident: $type:ty => $method:ident;)+) => {
        $(
            #[unsafe(no_mangle)]
            pub extern "C" fn $name(value: $type) -> $type {
                value.$method()
            }
        )+
    };
}

macro_rules! binary {
    ($($name:ident: $type:ty => $method:ident;)+) => {
        $(
            #[unsafe(no_mangle)]
            pub extern "C" fn $name(value: $type, other: $type) -> $type {
                value.$method(other)
            }
        )+
    };
}

unary! {
    f64_exp2: f64 => exp2;
    f32_acos: f32 => acos;
    f32_atan: f32 => atan;
    f32_sinh: f32 => sinh;
    f32_cosh: f32 => cosh;
    f32_tanh: f32 => tanh;
    f32_asinh: f32 => asinh;
    f32_atanh: f32 => atanh;
    f32_exp: f32 => exp;
    f32_exp_m1: f32 => exp_m1;
    f32_ln_1p: f32 => ln_1p;
    f32_log2: f32 => log2;
    f32_log10: f32 => log10;
}

binary! {
    f32_atan2: f32 => atan2;
    f32_log: f32 => log;
    f32_powf: f32 => powf;
}

#[unsafe(no_mangle)]
pub extern "C" fn f64_mul_add(value: f64, multiplier: f64, addend: f64) -> f64 {
    value.mul_add(multiplier, addend)
}
