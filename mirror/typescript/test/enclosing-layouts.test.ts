import { describe, expect, it } from "vitest";
import { enclosingLayout, unsizedLayout } from "../src/slice/sort/rust-layout.ts";

// Each case is a value rustc measures with `size_of_val` and `align_of_val`, on a 64-bit target.
describe("the layout of a value whose type ends in an unsized one", () => {
	it("lays the tail after the prefix at the tail's alignment", () => {
		// `Wrap { turns: u8, value: dyn Debug }` made of a `u8`, a `u64`, a `()` and a `[u16; 3]`.
		expect(enclosingLayout({ size: 1, align: 1 }, 1, 1, 0)).toEqual({ size: 2, align: 1 });
		expect(enclosingLayout({ size: 8, align: 8 }, 1, 1, 0)).toEqual({ size: 16, align: 8 });
		expect(enclosingLayout({ size: 0, align: 1 }, 1, 1, 0)).toEqual({ size: 1, align: 1 });
		expect(enclosingLayout({ size: 6, align: 2 }, 1, 1, 0)).toEqual({ size: 8, align: 2 });
	});

	it("rounds the whole up to the prefix's alignment where it is the larger", () => {
		// `Pair { first: u64, second: u16, rest: dyn Debug }` made of a `u32`, then in a `Wrap`.
		const inner = enclosingLayout({ size: 4, align: 4 }, 10, 8, 0);
		expect(inner).toEqual({ size: 16, align: 8 });
		expect(enclosingLayout(inner, 8, 1, 0)).toEqual({ size: 24, align: 8 });
		// The same `Pair` of five bytes, and a `Wrap` of no `u32`.
		expect(enclosingLayout(unsizedLayout({ size: 1, align: 1 }, 5), 10, 8, 0)).toEqual({ size: 16, align: 8 });
		expect(enclosingLayout(unsizedLayout({ size: 4, align: 4 }, 0), 1, 1, 0)).toEqual({ size: 4, align: 4 });
	});

	it("caps the tail's alignment at a packed struct's", () => {
		// `#[repr(C, packed(2))] Packed { flag: u8, tail: [u32] }` of three.
		expect(enclosingLayout(unsizedLayout({ size: 4, align: 4 }, 3), 1, 2, 2)).toEqual({ size: 14, align: 2 });
		// `packed(1)` lays the tail right after the prefix.
		expect(enclosingLayout({ size: 8, align: 8 }, 3, 1, 1)).toEqual({ size: 11, align: 1 });
	});

	it("counts past the largest exact number", () => {
		const huge = enclosingLayout({ size: 2n ** 60n, align: 8 }, 1, 1, 0);
		expect(huge).toEqual({ size: 2n ** 60n + 8n, align: 8 });
	});
});
