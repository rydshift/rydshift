//@ backend: swift
// What Swift cannot express is an error where it is, unless the build opts in to islands.
#![feature(portable_simd)]

use std::simd::u32x4;

pub fn first(values: &[u32]) -> u32 {
    let start = values.as_ptr();
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (memory accesses through raw pointers)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    // SAFETY: the slice is not empty where this is called.
    unsafe { *start }
}

pub fn shown(value: &u8) -> String {
    format!("{value:p}")
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (raw pointers)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}

unsafe extern "C" {
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (foreign items)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    pub fn abs(value: i32) -> i32;
}

pub fn pause() {
    // SAFETY: `nop` reads and writes nothing.
    unsafe { core::arch::asm!("nop") }
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (inline assembly)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}

pub fn doubled(lanes: u32x4) -> u32x4 {
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (SIMD vectors and intrinsics)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    lanes + lanes
}

#[repr(C)]
pub struct Halves {
    pub low: u16,
    pub high: u16,
}

pub fn halves(value: Halves) -> [u16; 2] {
    // SAFETY: `Halves` is two `u16`s in declaration order with no padding.
    unsafe { std::mem::transmute::<Halves, [u16; 2]>(value) }
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (`transmute` calls)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
}

pub union Bits {
    //~^ ERROR rydshift: the Swift back end cannot translate this Rust (unions)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    pub int: u32,
    pub float: f32,
}
