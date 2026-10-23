import { describe, expect, it } from "vitest";
import { Kernels } from "../src/kernels/index.ts";
import { libmF32, libmF64 } from "../src/num/libm/index.ts";

/** Values at the edges a float function treats apart, and an even spread between them. */
function inputs(single: boolean): number[] {
	const round = single ? Math.fround : (value: number) => value;
	const edges = [0, -0, 1, -1, 0.5, -0.5, 2, 10, -10, 100, 1e-7, -1e-7, 1e-40, 1e30, -1e30, Infinity, -Infinity, NaN];
	const spread = Array.from({ length: 401 }, (_, index) => (index - 200) / 37);
	return [...edges, ...spread].map(round);
}

/** The same value bit for bit, a NaN for a NaN. */
function same(kernel: number, port: number): boolean {
	return Object.is(kernel, port) || (Number.isNaN(kernel) && Number.isNaN(port));
}

describe("the kernels give what the port gives", () => {
	const unary: [string, (value: number) => number, (value: number) => number][] = [
		["f64 exp2", Kernels.f64Exp2, libmF64.exp2],
		["f32 acos", Kernels.f32Acos, libmF32.acos],
		["f32 atan", Kernels.f32Atan, libmF32.atan],
		["f32 sinh", Kernels.f32Sinh, libmF32.sinh],
		["f32 cosh", Kernels.f32Cosh, libmF32.cosh],
		["f32 tanh", Kernels.f32Tanh, libmF32.tanh],
		["f32 asinh", Kernels.f32Asinh, libmF32.asinh],
		["f32 atanh", Kernels.f32Atanh, libmF32.atanh],
		["f32 exp", Kernels.f32Exp, libmF32.exp],
		["f32 exp_m1", Kernels.f32ExpM1, libmF32.expM1],
		["f32 ln_1p", Kernels.f32Ln1p, libmF32.ln1p],
		["f32 log2", Kernels.f32Log2, libmF32.log2],
		["f32 log10", Kernels.f32Log10, libmF32.log10],
	];
	for (const [name, kernel, port] of unary) {
		it(name, () => {
			const single = name.startsWith("f32");
			const differing = inputs(single).filter((value) => !same(kernel(value), port(value)));
			expect(differing).toEqual([]);
		});
	}

	const binary: [string, (value: number, other: number) => number, (value: number, other: number) => number][] = [
		["f32 atan2", Kernels.f32Atan2, libmF32.atan2],
		["f32 log", Kernels.f32Log, libmF32.log],
		["f32 powf", Kernels.f32Powf, libmF32.powf],
	];
	for (const [name, kernel, port] of binary) {
		it(name, () => {
			const values = inputs(true).filter((_, index) => index % 7 === 0);
			const differing = values.flatMap((value) =>
				values.filter((other) => !same(kernel(value, other), port(value, other))).map((other) => [value, other]),
			);
			expect(differing).toEqual([]);
		});
	}

	it("f64 mul_add", () => {
		const values = inputs(false).filter((_, index) => index % 13 === 0);
		const differing = values.flatMap((value) =>
			values.flatMap((multiplier) =>
				values
					.filter((addend) => !same(Kernels.f64MulAdd(value, multiplier, addend), libmF64.mulAdd(value, multiplier, addend)))
					.map((addend) => [value, multiplier, addend]),
			),
		);
		expect(differing).toEqual([]);
	});
});
