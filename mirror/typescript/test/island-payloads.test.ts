import { describe, expect, it } from "vitest";
import { errorCopy, payloadCopy, registerObject, registerPayload } from "../src/island/registered.ts";
import type { Wire } from "../src/island/wire.ts";
import { text } from "../src/island/text-wire.ts";
import type { SortLayout } from "../src/slice/sort/layout.ts";

/** A vtable an error object of the test's has: an error's three records. */
function errorVtable(): object {
	return { Error: {}, Debug: {}, Display: {} };
}

/** A layout that names `identity`, as a type of the program's does. */
function named(identity: string): SortLayout {
	return { size: 8, align: 8, copy: false, freeze: true, dropFree: false, name: "Failure", identity };
}

/** A codec told apart from the message's by what it is. */
const island: Wire<unknown> = { encode: (writer, value) => text.encode(writer, String(value)), decode: (reader) => text.decode(reader) };

describe("payloads of io::Error", () => {
	it("are written by the island's codec once the crate registers them", () => {
		const identity = "0000000000000000000000000000a001";
		registerPayload(identity, island, errorVtable, named(identity));
		expect(errorCopy(identity)?.wire).toBe(island);
	});

	it("are written by the island's codec where a message copies them too", () => {
		const identity = "0000000000000000000000000000a002";
		registerObject("1:2", text, errorVtable, named(identity));
		expect(errorCopy(identity)?.wire).toBe(text);
		registerPayload(identity, island, errorVtable, named(identity));
		expect(errorCopy(identity)?.wire).toBe(island);
	});

	it("are found by the identity an object's layout names", () => {
		const identity = "0000000000000000000000000000a003";
		registerPayload(identity, island, errorVtable, named(identity));
		const found = payloadCopy({ data: "value", vtable: errorVtable(), layout: named(identity) });
		expect(found?.identity).toBe(identity);
		expect(found?.copy.wire).toBe(island);
	});

	it("are not found where no crate registered the type", () => {
		const identity = "0000000000000000000000000000a004";
		expect(errorCopy(identity)).toBeUndefined();
		expect(payloadCopy({ data: "value", vtable: errorVtable(), layout: named(identity) })).toBeUndefined();
	});
});
