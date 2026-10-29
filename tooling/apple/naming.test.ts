import { describe, expect, it } from "vitest";
import type { Binding } from "./bindings.ts";
import { ALWAYS } from "./model.ts";
import { nameBindings, RESERVED } from "./naming.ts";

function binding(precise: string, operation: Binding["operation"], base: string, labels: (string | null)[], rust: string[]): Binding {
	return {
		precise,
		what: precise,
		owner: "c:objc(cs)NSNumber",
		module: "foundation",
		operation,
		spelled: base,
		base,
		labels,
		set: false,
		throws: false,
		awaited: false,
		mainActor: false,
		isolation: null,
		availability: { macos: ALWAYS, ios: ALWAYS, catalyst: ALWAYS },
		declaredIn: null,
		receiver: "none",
		proof: "platform",
		token: null,
		delivery: null,
		parameters: rust.map((type, index) => ({ name: `value${index}`, label: labels[index] ?? null, type: { rust: type, swift: type }, built: false })),
		copied: [],
		output: null,
		references: new Set(),
	};
}

describe("naming", () => {
	it("names a binding by its own name where no other of its type has it", () => {
		const { names } = nameBindings([binding("a", "method", "components", ["separatedBy"], ["&str"]), binding("b", "init", "init", ["string"], ["&str"])], () => RESERVED);
		expect(names.get("a")).toBe("components");
		expect(names.get("b")).toBe("with_string");
	});

	it("tells overloads apart by their labels, then by what they take", () => {
		const { names } = nameBindings(
			[
				binding("a", "method", "compare", [null], ["&str"]),
				binding("b", "method", "compare", [null, "options"], ["&str", "CompareOptions"]),
				binding("c", "init", "init", ["value"], ["isize"]),
				binding("d", "init", "init", ["value"], ["f64"]),
			],
			() => RESERVED,
		);
		expect(names.get("a")).toBe("compare");
		expect(names.get("b")).toBe("compare_options");
		expect(names.get("c")).toBe("with_value_isize");
		expect(names.get("d")).toBe("with_value_f64");
	});

	it("names overloads by the types they differ in, and keeps a number with its word", () => {
		const { names } = nameBindings(
			[
				binding("a", "init", "init", ["base64Encoded", "options"], ["&str", "NsDataBase64DecodingOptions"]),
				binding("b", "init", "init", ["base64Encoded", "options"], ["&[u8]", "NsDataBase64DecodingOptions"]),
			],
			() => RESERVED,
		);
		expect(names.get("a")).toBe("with_base64_encoded_options_str");
		expect(names.get("b")).toBe("with_base64_encoded_options_u8");
	});

	it("leaves out what nothing tells apart, and what the type's impl already names", () => {
		const { names, skipped } = nameBindings([binding("a", "method", "clone", [], []), binding("b", "method", "same", [], []), binding("c", "method", "same", [], [])], () => RESERVED);
		expect(names.get("a")).toBe("clone_");
		expect(skipped.map((skip) => skip.what)).toEqual(["b", "c"]);
	});
});
