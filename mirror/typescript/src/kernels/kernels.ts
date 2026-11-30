// The float functions the port in `num/libm/` computes slowest, as Rust's own standard library
// computes them, compiled to WebAssembly from `mirror/runtime_kernels`. A program built with
// WebAssembly calls these in place of the port, which gives the same results bit for bit. Each
// is named for its type and the port's name for it (`f32Powf`, `f32ExpM1`).
//
// The module is small enough to carry as text and compile where this loads, so it is ready
// before anything that imports it runs, with nothing to fetch.
import { KERNELS } from "./bytes.ts";

const text = atob(KERNELS);
const bytes = new Uint8Array(text.length);
for (let index = 0; index < text.length; index += 1) bytes[index] = text.charCodeAt(index);
const instance = new WebAssembly.Instance(new WebAssembly.Module(bytes), {});

function exported(name: string): Function {
	const candidate = instance.exports[name];
	if (typeof candidate !== "function") throw new Error(`the kernels have no function \`${name}\``);
	return candidate;
}

function number(name: string, result: unknown): number {
	if (typeof result !== "number") throw new Error(`the kernel \`${name}\` gave no number`);
	return result;
}

type Unary = (value: number) => number;
type Binary = (value: number, other: number) => number;
type Ternary = (value: number, multiplier: number, addend: number) => number;

function unary(name: string): Unary {
	const kernel = exported(name);
	return (value) => number(name, kernel(value));
}

function binary(name: string): Binary {
	const kernel = exported(name);
	return (value, other) => number(name, kernel(value, other));
}

function ternary(name: string): Ternary {
	const kernel = exported(name);
	return (value, multiplier, addend) => number(name, kernel(value, multiplier, addend));
}

export const f64Exp2: Unary = unary("f64_exp2");
export const f64MulAdd: Ternary = ternary("f64_mul_add");
export const f32Acos: Unary = unary("f32_acos");
export const f32Atan: Unary = unary("f32_atan");
export const f32Atan2: Binary = binary("f32_atan2");
export const f32Sinh: Unary = unary("f32_sinh");
export const f32Cosh: Unary = unary("f32_cosh");
export const f32Tanh: Unary = unary("f32_tanh");
export const f32Asinh: Unary = unary("f32_asinh");
export const f32Atanh: Unary = unary("f32_atanh");
export const f32Exp: Unary = unary("f32_exp");
export const f32ExpM1: Unary = unary("f32_exp_m1");
export const f32Ln1p: Unary = unary("f32_ln_1p");
export const f32Log: Binary = binary("f32_log");
export const f32Log2: Unary = unary("f32_log2");
export const f32Log10: Unary = unary("f32_log10");
export const f32Powf: Binary = binary("f32_powf");
