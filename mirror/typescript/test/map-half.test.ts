import { describe, expect, it } from "vitest";
import { entriesByValue, keysByValue, valuesByValue } from "../src/collections/map-half.ts";
import { panic } from "../src/lang/panic.ts";
import type { EntryDrops } from "../src/collections/entry-drops.ts";

function logged(log: string[], explodes?: string): EntryDrops<string, string> {
	return {
		key: (key) => { log.push(key); },
		value: (value) => {
			log.push(value);
			if (value === explodes) panic(`drop of ${value}`);
		},
	};
}

const PAIRS = (): [string, string][] => [["a", "A"], ["b", "B"], ["c", "C"]];

describe("a map by value", () => {
	it("drops the entries it still holds, key then value", () => {
		const log: string[] = [];
		const entries = entriesByValue(PAIRS(), logged(log));
		entries.next();
		entries.drop();
		expect(log).toEqual(["b", "B", "c", "C"]);
	});

	it("gives keys from both ends, each value dropped as its key is taken", () => {
		const log: string[] = [];
		const drops = logged(log);
		const keys = keysByValue(entriesByValue(PAIRS(), drops), drops);
		expect(keys.next()).toBe("a");
		expect(keys.nextBack()).toBe("c");
		expect(keys.len()).toBe(1);
		keys.drop();
		expect(log).toEqual(["A", "C", "b", "B"]);
	});

	it("gives values, each key dropped as its value is taken", () => {
		const log: string[] = [];
		const drops = logged(log);
		const values = valuesByValue(entriesByValue(PAIRS(), drops), drops);
		expect(values.next()).toBe("A");
		expect(log).toEqual(["a"]);
	});

	it("loses the key whose value's drop panics, as Rust's closure does", () => {
		const log: string[] = [];
		const drops = logged(log, "A");
		const keys = keysByValue(entriesByValue(PAIRS(), drops), drops);
		expect(() => keys.next()).toThrow("drop of A");
		expect(log).toEqual(["A"]);
	});
});
