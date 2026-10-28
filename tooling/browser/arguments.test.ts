import { describe, expect, it } from "vitest";
import { folded } from "./arguments.ts";
import type { RustFunction } from "./signatures.ts";

function function_(name: string, operation: string, parameters: readonly [string, string][], binding = `method = "${operation}"`): RustFunction {
	return {
		name,
		operation,
		binding,
		receiver: { kind: "self" },
		token: null,
		parameters: parameters.map(([parameter, rust]) => ({ name: parameter, rust, ts: "unknown" })),
		returns: "()",
		tsReturns: "undefined",
		docs: [],
		exceptionEnum: null,
		exceptions: [],
		promise: false,
	};
}

const SIX: [string, string][] = ["a", "b", "c", "d", "e", "f"].map((name) => [name, "f64"]);

describe("folded", () => {
	it("leaves a function that takes seven, its receiver counted", () => {
		const { functions, structs } = folded("Canvas", [function_("draw", "draw", SIX)]);
		expect(structs).toEqual([]);
		expect(functions[0]?.parameters).toHaveLength(6);
	});

	it("makes the parameters of one that takes more a struct, with a lifetime where they borrow", () => {
		const { functions, structs } = folded("Canvas", [function_("draw", "draw", [...SIX, ["image", "&Element"]])]);
		expect(functions[0]?.parameters).toEqual([{ name: "arguments", rust: "CanvasDrawArguments<'_>", ts: "unknown, unknown, unknown, unknown, unknown, unknown, unknown" }]);
		expect(structs[0]?.name).toBe("CanvasDrawArguments");
		expect(structs[0]?.text).toContain("pub struct CanvasDrawArguments<'a> {");
		expect(structs[0]?.text).toContain("    pub image: &'a Element,\n");
		expect(structs[0]?.text).toContain("rydshift_tool::web(arguments)");
	});

	it("names each of an operation's forms that take too many by the arguments only it takes", () => {
		const pixels = function_("upload_with_pixels", "upload", [...SIX, ["pixels", "&[u8]"]]);
		const offset = function_("upload_with_offset", "upload", [...SIX, ["offset", "u32"]]);
		expect(folded("Gl", [pixels, offset]).structs.map((struct) => struct.name)).toEqual(["GlUploadPixelsArguments", "GlUploadOffsetArguments"]);
	});

	it("refuses one that spreads its last parameter", () => {
		expect(() => folded("Canvas", [function_("draw", "draw", [...SIX, ["rest", "&[f64]"]], `method = "draw", variadic`)])).toThrow("spreads its last");
	});
});
