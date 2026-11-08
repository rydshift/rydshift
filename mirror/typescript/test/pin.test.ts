import { describe, expect, it } from "vitest";
import { I32, Pin } from "../src/index.ts";
import { DefaultHasher } from "../src/hash/sip.ts";

type Pointer = { value: number };

const view = { deref: (pointer: Pointer): number => pointer.value };

describe("Pin records", () => {
	it("clone their pointer and compare its target", () => {
		const clone = { clone: (pointer: Pointer): Pointer => ({ ...pointer }) };
		expect(Pin.Clone(clone)).toBe(clone);
		expect(Pin.PartialEq(view, view, I32.PartialEq).eq({ value: 3 }, { value: 3 })).toBe(true);
		const order = Pin.PartialOrd(view, view, I32.PartialOrd);
		expect(order.partialCmp({ value: 2 }, { value: 5 })).toBe("Less");
		expect(order.gt?.({ value: 8 }, { value: 5 })).toBe(true);
		expect(Pin.Ord(view, I32.Ord).cmp({ value: 9 }, { value: 5 })).toBe("Greater");
	});

	it("hashes its target", () => {
		const pinnedState = new DefaultHasher();
		const targetState = new DefaultHasher();
		Pin.Hash(view, I32.Hash).hash({ value: 17 }, pinnedState);
		I32.Hash.hash(17, targetState);
		expect(pinnedState.finish()).toBe(targetState.finish());
	});
});
