import { describe, expect, it } from "vitest";
import { composedIdentity, setComposedIdentities } from "../src/lang/type-id.ts";
import { identified, identityOf, tuple } from "../src/slice/sort/compose.ts";

const TEMPLATE = "000000000000000a000000000000000b";
const BYTE = "00000000000000010000000000000002";
const WORD = "00000000000000030000000000000004";
const PAIR = "00000000000000050000000000000006";

const layout = (identity: string) => ({ size: 1, align: 1, copy: true, freeze: true, dropFree: true, name: "u8", identity });

describe("the identity of a composed type", () => {
	it("is the program's table's, keyed by its template and its atoms' identities in order", () => {
		setComposedIdentities([[TEMPLATE, [BYTE, WORD], PAIR]]);
		expect(composedIdentity(TEMPLATE, [BYTE, WORD])).toBe(PAIR);
		expect(() => composedIdentity(TEMPLATE, [WORD, BYTE])).toThrow("did not tabulate");
	});

	it("is kept where a package the program imports adds its own", () => {
		setComposedIdentities([[TEMPLATE, [BYTE, WORD], PAIR]]);
		setComposedIdentities([[TEMPLATE, [WORD, WORD], WORD]]);
		expect(composedIdentity(TEMPLATE, [BYTE, WORD])).toBe(PAIR);
		expect(composedIdentity(TEMPLATE, [WORD, WORD])).toBe(WORD);
	});

	it("is looked up where generic code reads it, and absent of a layout no generic code reads it of", () => {
		setComposedIdentities([[TEMPLATE, [BYTE, WORD], PAIR]]);
		const parts = [layout(BYTE), layout(WORD)];
		const composed = tuple(parts);
		expect(composed.identity).toBeNull();
		expect(() => identityOf(composed)).toThrow("no generic code reads");
		expect(identityOf(identified(composed, TEMPLATE, parts))).toBe(PAIR);
	});
});
