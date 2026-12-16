import { describe, expect, it } from "vitest";
import { I32, Pin } from "../src/index.ts";
import { DefaultHasher } from "../src/hash/sip.ts";

type Pointer = { value: number };

const view = { deref: (pointer: Pointer): number => pointer.value };

describe("Pin records", () => {
	it("clone their pointer and compare its target", () => {
		const cloneFrom = (target: Pointer, source: Pointer): undefined => {
			target.value = source.value * 10;
		};
		const clone = { clone: (pointer: Pointer): Pointer => ({ ...pointer }), cloneFrom };
		const pinned = Pin.Clone(clone);
		const original = { value: 4 };
		const cloned = pinned.clone(original);
		expect(cloned).toEqual(original);
		expect(cloned).not.toBe(original);
		// A pin derives `Clone`, so its `clone_from` is the provided one and not its pointer's.
		expect("cloneFrom" in pinned).toBe(false);
		const shown = { fmt: (): undefined => undefined };
		expect(Pin.Pointer(shown)).toBe(shown);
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
