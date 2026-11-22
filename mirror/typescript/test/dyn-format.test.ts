import { describe, expect, it } from "vitest";
import { Pointer } from "../src/lang/dyn.ts";
import { type Formatter, writeStrFormatter } from "../src/fmt/fmt.ts";
import { shown } from "../src/fmt/text.ts";

describe("a trait object's formatting record", () => {
	// A `dyn fmt::Pointer` writes by the record its vtable holds, the value's own impl.
	it("writes a Pointer object by the record its vtable holds", () => {
		const object = {
			data: 4,
			vtable: {
				Pointer: {
					fmt: (value: number, formatter: Formatter) => writeStrFormatter(formatter, `spot ${value}`),
				},
			},
		};
		expect(shown(object, Pointer.fmt)).toBe("spot 4");
	});
});
