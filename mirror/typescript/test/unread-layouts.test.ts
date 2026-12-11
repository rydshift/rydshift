import { describe, expect, it } from "vitest";
import { setComposedIdentities } from "../src/lang/type-id.ts";
import { identified, identityOf, setTabled, tabled, tuple, unread } from "../src/slice/sort/compose.ts";
import { setTabledCodecs, tabledCodec, UNREAD_CODEC } from "../src/island/handles.ts";

const TEMPLATE = "000000000000000c000000000000000d";
const BYTE = "00000000000000070000000000000008";
const WORD = "00000000000000090000000000000001";
const PAIR = "000000000000000e000000000000000f";

const layout = (identity: string) => ({ size: 1, align: 1, copy: true, freeze: true, dropFree: true, name: "u8", identity });

describe("a layout a call hands for a type that does not exist there", () => {
	it("is handed, and fails where any of it is read", () => {
		const handed = [unread];
		expect(handed).toHaveLength(1);
		expect(() => unread.size).toThrow("only for an impl it does not select");
		expect(() => unread.name).toThrow("only for an impl it does not select");
		expect(() => unread.niche).toThrow("only for an impl it does not select");
		expect(() => identityOf(unread)).toThrow("only for an impl it does not select");
	});

	it("is looked up in the table without failing, and fails where read, where the build did not tabulate it", () => {
		const parts = [layout(BYTE), layout(WORD)];
		setTabled([[TEMPLATE, [BYTE, WORD], { ...layout(PAIR), size: 2, name: "(u8, u16)" }]]);
		expect(tabled(TEMPLATE, parts).name).toBe("(u8, u16)");
		const missing = tabled(TEMPLATE, [layout(WORD), layout(BYTE)]);
		expect(() => missing.size).toThrow("did not tabulate");
		expect(() => missing.copy).toThrow("did not tabulate");
	});

	it("keeps its composed layout, and fails where its identity is read, where the build did not tabulate the identity", () => {
		setComposedIdentities([[TEMPLATE, [BYTE, WORD], PAIR]]);
		const parts = [layout(BYTE), layout(WORD)];
		expect(identityOf(identified(tuple(parts), TEMPLATE, parts))).toBe(PAIR);
		const reversed = [layout(WORD), layout(BYTE)];
		const missing = identified(tuple(reversed), TEMPLATE, reversed);
		expect(missing.size).toBe(2);
		expect(() => identityOf(missing)).toThrow("did not tabulate");
	});

	it("as a codec, fails where read, as does one the build did not tabulate", () => {
		setTabledCodecs([]);
		const missing = tabledCodec(TEMPLATE, [layout(BYTE)]);
		expect(() => missing.wire).toThrow("did not tabulate");
		expect(() => UNREAD_CODEC.eq).toThrow("only for an impl it does not select");
	});
});
