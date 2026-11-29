//! The C library's math as Rust's own libm computes it. A program that links this crate calls
//! these for every float function Rust takes from the C library, in place of the platform's,
//! whose last digit varies by platform and by processor: parity's native reference is then
//! the math Rust brings where it brings its own, which the runtimes port.

use core::hint::black_box;

macro_rules! exported {
    ($($name:ident($($argument:ident: $type:ty),+) -> $output:ty;)+) => {
        $(
            #[unsafe(no_mangle)]
            pub extern "C" fn $name($($argument: $type),+) -> $output {
                libm::$name($($argument),+)
            }
        )+

        /// Holds each export of a value.
        fn held() {
            $(black_box($name as extern "C" fn($($type),+) -> $output);)+
        }
    };
}

exported! {
    sin(value: f64) -> f64;
    cos(value: f64) -> f64;
    tan(value: f64) -> f64;
    asin(value: f64) -> f64;
    acos(value: f64) -> f64;
    atan(value: f64) -> f64;
    atan2(value: f64, other: f64) -> f64;
    sinh(value: f64) -> f64;
    cosh(value: f64) -> f64;
    tanh(value: f64) -> f64;
    asinh(value: f64) -> f64;
    acosh(value: f64) -> f64;
    exp(value: f64) -> f64;
    exp2(value: f64) -> f64;
    expm1(value: f64) -> f64;
    log(value: f64) -> f64;
    log2(value: f64) -> f64;
    log10(value: f64) -> f64;
    log1p(value: f64) -> f64;
    pow(base: f64, exponent: f64) -> f64;
    hypot(value: f64, other: f64) -> f64;
    cbrt(value: f64) -> f64;
    fma(value: f64, multiplier: f64, addend: f64) -> f64;
    tgamma(value: f64) -> f64;
    erf(value: f64) -> f64;
    erfc(value: f64) -> f64;
    sinf(value: f32) -> f32;
    cosf(value: f32) -> f32;
    tanf(value: f32) -> f32;
    asinf(value: f32) -> f32;
    acosf(value: f32) -> f32;
    atanf(value: f32) -> f32;
    atan2f(value: f32, other: f32) -> f32;
    sinhf(value: f32) -> f32;
    coshf(value: f32) -> f32;
    tanhf(value: f32) -> f32;
    asinhf(value: f32) -> f32;
    acoshf(value: f32) -> f32;
    expf(value: f32) -> f32;
    exp2f(value: f32) -> f32;
    expm1f(value: f32) -> f32;
    logf(value: f32) -> f32;
    log2f(value: f32) -> f32;
    log10f(value: f32) -> f32;
    log1pf(value: f32) -> f32;
    powf(base: f32, exponent: f32) -> f32;
    hypotf(value: f32, other: f32) -> f32;
    cbrtf(value: f32) -> f32;
    fmaf(value: f32, multiplier: f32, addend: f32) -> f32;
    tgammaf(value: f32) -> f32;
    erff(value: f32) -> f32;
    erfcf(value: f32) -> f32;
}

/// The logarithm of the gamma function of `value`, and its sign written through `sign`.
///
/// # Safety
///
/// `sign` points at an `int` the caller may write, as the C library's contract has it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lgamma_r(value: f64, sign: *mut i32) -> f64 {
    let (logarithm, found) = libm::lgamma_r(value);
    // SAFETY: the caller hands a pointer to an `int` it owns, as `lgamma_r`'s contract has it.
    unsafe { sign.write(found) };
    logarithm
}

/// The logarithm of the gamma function of `value`, and its sign written through `sign`.
///
/// # Safety
///
/// `sign` points at an `int` the caller may write, as the C library's contract has it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lgammaf_r(value: f32, sign: *mut i32) -> f32 {
    let (logarithm, found) = libm::lgammaf_r(value);
    // SAFETY: the caller hands a pointer to an `int` it owns, as `lgammaf_r`'s contract has it.
    unsafe { sign.write(found) };
    logarithm
}

/// The sine and cosine of `value`, written through `sine` and `cosine`, which LLVM calls where a
/// program takes both of one value.
///
/// # Safety
///
/// `sine` and `cosine` point at `double`s the caller may write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sincos(value: f64, sine: *mut f64, cosine: *mut f64) {
    let (sin, cos) = libm::sincos(value);
    // SAFETY: the caller hands pointers to two `double`s it owns, as `sincos`'s contract has it.
    unsafe {
        sine.write(sin);
        cosine.write(cos);
    }
}

/// The sine and cosine of `value`, written through `sine` and `cosine`, which LLVM calls where a
/// program takes both of one value.
///
/// # Safety
///
/// `sine` and `cosine` point at `float`s the caller may write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sincosf(value: f32, sine: *mut f32, cosine: *mut f32) {
    let (sin, cos) = libm::sincosf(value);
    // SAFETY: the caller hands pointers to two `float`s it owns, as `sincosf`'s contract has it.
    unsafe {
        sine.write(sin);
        cosine.write(cos);
    }
}

/// Holds each export, so the linker takes these definitions for the program even where the
/// calls of them are read after this crate.
pub fn linked() {
    held();
    black_box(lgamma_r as unsafe extern "C" fn(f64, *mut i32) -> f64);
    black_box(lgammaf_r as unsafe extern "C" fn(f32, *mut i32) -> f32);
    black_box(sincos as unsafe extern "C" fn(f64, *mut f64, *mut f64));
    black_box(sincosf as unsafe extern "C" fn(f32, *mut f32, *mut f32));
}
