#[path = "oracle/float_text.rs"]
mod float_text;
mod integers;
mod output;
mod text;

macro_rules! unary {
    ($name:ident, $type:ty, $method:ident) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn $name(value: $type) -> $type {
            value.$method()
        }
    };
}

macro_rules! binary {
    ($name:ident, $type:ty, $method:ident) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn $name(value: $type, other: $type) -> $type {
            value.$method(other)
        }
    };
}

unary!(kernel_f64_sin, f64, sin);
unary!(kernel_f64_cos, f64, cos);
unary!(kernel_f64_tan, f64, tan);
unary!(kernel_f64_asin, f64, asin);
unary!(kernel_f64_acos, f64, acos);
unary!(kernel_f64_atan, f64, atan);
binary!(kernel_f64_atan2, f64, atan2);
unary!(kernel_f64_sinh, f64, sinh);
unary!(kernel_f64_cosh, f64, cosh);
unary!(kernel_f64_tanh, f64, tanh);
unary!(kernel_f64_asinh, f64, asinh);
unary!(kernel_f64_acosh, f64, acosh);
unary!(kernel_f64_atanh, f64, atanh);
unary!(kernel_f64_exp, f64, exp);
unary!(kernel_f64_exp2, f64, exp2);
unary!(kernel_f64_exp_m1, f64, exp_m1);
unary!(kernel_f64_ln, f64, ln);
unary!(kernel_f64_ln_1p, f64, ln_1p);
unary!(kernel_f64_log2, f64, log2);
unary!(kernel_f64_log10, f64, log10);
binary!(kernel_f64_log, f64, log);
binary!(kernel_f64_powf, f64, powf);
unary!(kernel_f64_cbrt, f64, cbrt);
binary!(kernel_f64_hypot, f64, hypot);

#[unsafe(no_mangle)]
pub extern "C" fn kernel_f64_sin_cos_sin(value: f64) -> f64 {
    value.sin_cos().0
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_f64_sin_cos_cos(value: f64) -> f64 {
    value.sin_cos().1
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_f64_powi(value: f64, exponent: i32) -> f64 {
    value.powi(exponent)
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_f64_mul_add(value: f64, multiplier: f64, addend: f64) -> f64 {
    value.mul_add(multiplier, addend)
}

unary!(kernel_f32_sin, f32, sin);
unary!(kernel_f32_cos, f32, cos);
unary!(kernel_f32_tan, f32, tan);
unary!(kernel_f32_asin, f32, asin);
unary!(kernel_f32_acos, f32, acos);
unary!(kernel_f32_atan, f32, atan);
binary!(kernel_f32_atan2, f32, atan2);
unary!(kernel_f32_sinh, f32, sinh);
unary!(kernel_f32_cosh, f32, cosh);
unary!(kernel_f32_tanh, f32, tanh);
unary!(kernel_f32_asinh, f32, asinh);
unary!(kernel_f32_acosh, f32, acosh);
unary!(kernel_f32_atanh, f32, atanh);
unary!(kernel_f32_exp, f32, exp);
unary!(kernel_f32_exp2, f32, exp2);
unary!(kernel_f32_exp_m1, f32, exp_m1);
unary!(kernel_f32_ln, f32, ln);
unary!(kernel_f32_ln_1p, f32, ln_1p);
unary!(kernel_f32_log2, f32, log2);
unary!(kernel_f32_log10, f32, log10);
binary!(kernel_f32_log, f32, log);
binary!(kernel_f32_powf, f32, powf);
unary!(kernel_f32_cbrt, f32, cbrt);
binary!(kernel_f32_hypot, f32, hypot);

#[unsafe(no_mangle)]
pub extern "C" fn kernel_f32_sin_cos_sin(value: f32) -> f32 {
    value.sin_cos().0
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_f32_sin_cos_cos(value: f32) -> f32 {
    value.sin_cos().1
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_f32_powi(value: f32, exponent: i32) -> f32 {
    value.powi(exponent)
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_f32_mul_add(value: f32, multiplier: f32, addend: f32) -> f32 {
    value.mul_add(multiplier, addend)
}
