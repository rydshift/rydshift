import { describe, expect, it } from "vitest";
import { of, record as runtimeRecord } from "../src/hash/forwarding.ts";
import { Hasher } from "../src/hash/hash.ts";
import { DefaultHasher } from "../src/hash/sip.ts";
import { cloneRecord } from "../src/iter/clone.ts";
import type { IteratorRecord } from "../src/iter/iter.ts";
import { fromRecord } from "../src/iter/sources.ts";
import { type Option, some } from "../src/option/option.ts";
import { asRef, cell, deref, lent, lentField, type Ref } from "../src/lang/ref.ts";
import { arrayOf } from "../src/vec/indexing.ts";

type Phase = "First" | "Second" | "Done";

/** The record of an iterator that is the name of its own state, as a program's enum is. */
const phases: IteratorRecord<Phase, number> = {
	next(iterator: Phase | Ref<Phase>): Option<number> {
		const place = asRef(iterator);
		switch (place.v) {
			case "First":
				place.v = "Second";
				return some(1);
			case "Second":
				place.v = "Done";
				return some(2);
			case "Done":
				return undefined;
		}
	},
};

function start(): Phase {
	return "First";
}

describe("what generic code lends of an iterator or a hasher", () => {
	it("lends an object as itself and a value as its place", () => {
		const object = { steps: 0 };
		const holder = { object, phase: start() };
		expect(lent(cell(object))).toBe(object);
		expect(lentField(holder, "object")).toBe(object);
		const place = asRef<Phase>(lentField(holder, "phase"));
		place.v = "Done";
		expect(holder.phase).toBe("Done");
	});

	it("steps a value in the field that holds it", () => {
		const holder = { phase: start() };
		expect(fromRecord(lentField(holder, "phase"), phases).next()).toBe(1);
		expect(holder.phase).toBe("Second");
	});

	it("steps and drops a value it owns", () => {
		const dropped: Phase[] = [];
		const iterator = fromRecord(start(), phases, (phase) => dropped.push(phase));
		expect(iterator.next()).toBe(1);
		iterator.drop();
		expect(dropped).toEqual(["Second"]);
	});

	it("clones a value where it stands, and each goes on alone", () => {
		const iterator = fromRecord(start(), phases);
		iterator.next();
		const copy = cloneRecord<Phase, number>({ clone: (phase) => phase }).clone(iterator);
		expect(iterator.next()).toBe(2);
		expect(iterator.next()).toBe(undefined);
		expect(copy.next()).toBe(2);
	});

	it("hashes into a value's place", () => {
		const held = { count: 0n };
		const hasher = of(lentField(held, "count"), {
			write(target, bytes) {
				asRef(target).v += BigInt(arrayOf(bytes).length);
				return undefined;
			},
			finish: (target) => deref(target),
		});
		hasher.writeU32(7);
		hasher.writeU8(7);
		expect(hasher.finish()).toBe(5n);
		expect(held.count).toBe(5n);
	});

	it("hands the runtime's hasher on as itself", () => {
		const hasher: Hasher = new DefaultHasher();
		expect(of(hasher, runtimeRecord)).toBe(hasher);
		expect(of(cell(hasher), runtimeRecord)).toBe(hasher);
	});
});
