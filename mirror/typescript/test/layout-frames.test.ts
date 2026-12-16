import { describe, expect, it } from "vitest";
import { unframed } from "../src/slice/sort/compose.ts";
import { framed, framing } from "../src/slice/sort/frames.ts";

const layout = (name: string, size: number) => ({ size, align: size, copy: true, freeze: true, dropFree: true, name, identity: null });

describe("the layouts a call hands the methods it reaches", () => {
	it("are read from the innermost frame that names the method", () => {
		const byte = layout("u8", 1);
		const word = layout("u32", 4);
		const read = framing([["fold", [byte]]], () =>
			framing([["hash", [word]]], () => [framed("fold", 0).name, framed("hash", 0).name]),
		);
		expect(read).toEqual(["u8", "u32"]);
		const shadowed = framing([["fold", [byte]]], () => framing([["fold", [word]]], () => framed("fold", 0).name));
		expect(shadowed).toBe("u32");
	});

	it("are gone once the call ends, or throws", () => {
		framing([["fold", [layout("u8", 1)]]], () => 0);
		expect(() => framed("fold", 0)).toThrow("runs under no call");
		expect(() =>
			framing([["fold", [layout("u8", 1)]]], () => {
				throw new Error("panicked");
			}),
		).toThrow("panicked");
		expect(() => framed("fold", 0)).toThrow("runs under no call");
	});

	it("fail where a parameter the calling code gives no type of is read", () => {
		expect(() => framing([["fold", [unframed]]], () => framed("fold", 0).size)).toThrow("gives no type of");
	});
});
