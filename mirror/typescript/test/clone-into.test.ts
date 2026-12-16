import { describe, expect, it } from "vitest";
import { cloneInto, cloneIntoSlice, cloneIntoString, cloneIntoText, cloneIntoValue, copyIntoSlice } from "../src/borrow/clone-into.ts";
import { CloneArray, CloneArrayCopies, CloneBoxedSlice, CloneCopies, CloneVec } from "../src/vec/records.ts";
import { CloneProvided } from "../src/mem/clone-from.ts";
import { Clone as CloneOption, type Option } from "../src/option/option.ts";
import { Clone as CloneResult, type Result } from "../src/result/result.ts";
import { CloneRustString } from "../src/string/records.ts";
import { withCapacity } from "../src/string/basics.ts";
import type { ToOwned } from "../src/borrow/cow.ts";
import type { Ref } from "../src/lang/ref.ts";
import { ref } from "../src/lang/ref.ts";
import type { Clone } from "../src/lang/traits.ts";
import { from } from "../src/string/basics.ts";
import type { RustString } from "../src/string/rust-string.ts";

/** A place holding `value`, read back through `read`. */
function place<T>(value: T): { at: Ref<T>; read: () => T } {
	let held = value;
	return {
		at: ref(() => held, (written: T) => {
			held = written;
		}),
		read: () => held,
	};
}

/** `Clone` of numbers, which notes each clone and each `clone_from` it makes. */
function noting(seen: string[], withCloneFrom: boolean): Clone<number> {
	return {
		clone: (value: number) => {
			seen.push(`clone ${value}`);
			return value;
		},
		...(withCloneFrom
			? {
				cloneFrom: (target: number | Ref<number>, source: number) => {
					seen.push(`clone_from ${source}`);
					if (typeof target !== "number") target.v = source;
					return undefined;
				},
			}
			: {}),
	};
}

describe("clone_into", () => {
	it("writes what to_owned makes over the place and drops what was there, where the impl has none of its own", () => {
		const dropped: number[] = [];
		const doubled: ToOwned<number, number> = {
			toOwned: (value) => value * 2,
			owned_0: { borrow: (owned) => owned / 2 },
			Owned_drop: (value) => {
				dropped.push(value);
			},
		};
		const target = place(8);
		cloneInto(doubled, 3, target.at);
		expect(target.read()).toBe(6);
		expect(dropped).toEqual([8]);
	});

	it("calls the impl's own where it has one", () => {
		const seen: string[] = [];
		const own: ToOwned<number, number> = {
			toOwned: (value) => value,
			owned_0: { borrow: (owned) => owned },
			cloneInto: (value) => {
				seen.push(`own ${value}`);
				return undefined;
			},
		};
		cloneInto(own, 4, place(0).at);
		expect(seen).toEqual(["own 4"]);
	});

	it("clones a value into its place by its clone_from, or by a clone where it has none", () => {
		const seen: string[] = [];
		const target = place(1);
		cloneIntoValue(noting(seen, true), 5, target.at);
		cloneIntoValue(noting(seen, false), 6, target.at);
		expect(seen).toEqual(["clone_from 5", "clone 6"]);
		expect(target.read()).toBe(6);
	});

	it("cuts a vector to the slice's length, clones over what is left and clones the rest onto it", () => {
		const seen: string[] = [];
		const dropped: number[] = [];
		const longer = [9, 8, 7];
		cloneIntoSlice(noting(seen, true), [1], longer, (value) => {
			dropped.push(value);
		});
		expect(longer).toEqual([1]);
		expect(dropped).toEqual([8, 7]);
		const shorter = [9];
		cloneIntoSlice(noting(seen, true), [2, 3], shorter);
		expect(shorter).toEqual([2, 3]);
		expect(seen).toEqual(["clone_from 1", "clone_from 2", "clone 3"]);
	});

	it("writes text over a string, which keeps its room", () => {
		const string = place<RustString>(from("a much longer text"));
		const room = string.read().cap;
		cloneIntoString("short", string.at);
		expect(string.read().text).toBe("short");
		expect(string.read().cap).toBe(room);
		const text = place("old");
		cloneIntoText("new", text.at);
		expect(text.read()).toBe("new");
	});
});

describe("a vector's clone_from", () => {
	it("is the clone_into of the source's elements", () => {
		const seen: string[] = [];
		const dropped: number[] = [];
		const record = CloneVec(noting(seen, true), (value: number) => {
			dropped.push(value);
		});
		const longer = [1, 2, 3];
		record.cloneFrom?.(longer, [7]);
		expect(longer).toEqual([7]);
		expect(dropped).toEqual([2, 3]);
		const shorter = [4];
		record.cloneFrom?.(shorter, [8, 9]);
		expect(shorter).toEqual([8, 9]);
		expect(seen).toEqual(["clone_from 7", "clone_from 8", "clone 9"]);
	});

	it("copies elements that are Copy, by their copy and without their clone", () => {
		const seen: string[] = [];
		const copies = [{ at: 1 }];
		const source = [{ at: 5 }, { at: 6 }];
		const loud: Clone<{ at: number }> = {
			clone: (value) => {
				seen.push(`clone ${value.at}`);
				return { at: value.at };
			},
		};
		CloneCopies(loud, (value: { at: number }) => ({ at: value.at })).cloneFrom?.(copies, source);
		expect(copies).toEqual(source);
		expect(copies[0]).not.toBe(source[0]);
		expect(seen).toEqual([]);
		const numbers = [1];
		copyIntoSlice([2, 3], numbers);
		expect(numbers).toEqual([2, 3]);
	});
});

describe("the standard library's own clone_from", () => {
	const noted = (seen: string[]): Clone<number> => noting(seen, true);

	it("clones an option's payload from the source's, or replaces it and drops what it held", () => {
		const seen: string[] = [];
		const record = CloneOption(noted(seen), (value: number) => {
			seen.push(`drop ${value}`);
		});
		const both = place<Option<number>>(1);
		record.cloneFrom?.(both.at, 2);
		const emptied = place<Option<number>>(3);
		record.cloneFrom?.(emptied.at, null);
		expect([both.read(), emptied.read()]).toEqual([2, null]);
		expect(seen).toEqual(["clone_from 2", "drop 3"]);
	});

	it("clones a result's payload from the source's of its variant", () => {
		const seen: string[] = [];
		const record = CloneResult(noted(seen), noted(seen), undefined, (error: number) => {
			seen.push(`drop error ${error}`);
		});
		const held = place<Result<number, number>>({ ok: true, value: 1 });
		record.cloneFrom?.(held.at, { ok: true, value: 2 });
		record.cloneFrom?.(held.at, { ok: false, error: 3 });
		record.cloneFrom?.(held.at, { ok: false, error: 4 });
		expect(held.read()).toEqual({ ok: false, error: 4 });
		expect(seen).toEqual(["clone_from 2", "clone 3", "clone_from 4"]);
	});

	it("keeps a string's room", () => {
		const string = place<RustString>(withCapacity(64));
		CloneRustString.cloneFrom(string.at, from("after"));
		expect(string.read().text).toBe("after");
		expect(string.read().cap).toBe(64);
	});

	it("clones an array's elements from the source's, and copies an array of copies", () => {
		const seen: string[] = [];
		const array = [1, 2];
		CloneArray(noted(seen)).cloneFrom?.(array, [3, 4]);
		const copies = [5];
		CloneArrayCopies<number>().cloneFrom?.(copies, [6]);
		expect([array, copies]).toEqual([[3, 4], [6]]);
		expect(seen).toEqual(["clone_from 3", "clone_from 4"]);
	});

	it("replaces a boxed slice of another length and drops its elements", () => {
		const seen: string[] = [];
		const record = CloneBoxedSlice(noted(seen), (value: number) => {
			seen.push(`drop ${value}`);
		});
		const boxed = place([1]);
		record.cloneFrom?.(boxed.at, [2]);
		record.cloneFrom?.(boxed.at, [3, 4]);
		expect(boxed.read()).toEqual([3, 4]);
		expect(seen).toEqual(["clone_from 2", "clone 3", "clone 4", "drop 2"]);
	});

	it("leaves a derived Clone's clone_from the provided one", () => {
		expect(CloneProvided(noted([])).cloneFrom).toBeUndefined();
	});
});
