import { describe, expect, it } from "vitest";
import { u32 } from "../src/island/codec.ts";
import {
	copiedHandle,
	copyHandle,
	handle,
	Handle,
	HandleElements,
	handleElements,
	release,
	WideHandle,
	wideHandle,
} from "../src/island/handle.ts";
import { begin, send } from "../src/island/island.ts";
import { finish, of, type Wire } from "../src/island/wire.ts";
import { ownedVec } from "../src/island/runs.ts";
import { string } from "../src/island/text-wire.ts";
import { RustPanic } from "../src/lang/panic.ts";
import { probe, thrown, written } from "./island-probe.ts";

/** A place beside a tally the island keeps, as `probe_tallies` gives them back. */
const placed: Wire<[number, Handle]> = of<[number, Handle]>({
	encode(writer, [place, tally]) {
		u32.encode(writer, place);
		handle.encode(writer, tally);
	},
	decode: (reader) => [u32.decode(reader), handle.decode(reader)],
});

describe("a value that stays in an island", () => {
	it("is given back in a vector beside what crosses as bytes, each held by its own handle", async () => {
		const island = await probe();
		const made = begin();
		ownedVec(string).encode(made, ["pears", "plums"]);
		const answer = send(island, "probe_tallies", made);
		const tallies = ownedVec(placed).decode(answer);
		finish(answer);
		expect(tallies.map(([place]) => place)).toEqual([0, 1]);
		const names = tallies.map(([, tally]) => {
			const asked = begin();
			handle.encode(asked, tally);
			const named = send(island, "probe_name", asked);
			const name = string.decode(named);
			expect(handle.decode(named).address).toBe(tally.address);
			finish(named);
			return name;
		});
		expect(names).toEqual(["pears", "plums"]);
		expect(new Set(tallies.map(([, tally]) => tally.address)).size).toBe(2);
		const { output } = written(() => {
			for (const [, tally] of tallies) release(island, "probe_release_tally", tally);
		});
		expect(output).toBe("pears dropped at 0\n0 each\nplums dropped at 1\n1 each\n");
	});

	it("is held by its handle, lent by it, and changed where it is", async () => {
		const island = await probe();
		const made = begin();
		string.encode(made, "apples");
		const answer = send(island, "probe_tally", made);
		const tally = handle.decode(answer);
		finish(answer);
		expect(tally).toBeInstanceOf(Handle);
		for (const expected of [1, 2, 3]) {
			const writer = begin();
			handle.encode(writer, tally);
			const counted = send(island, "probe_count", writer);
			expect(u32.decode(counted)).toBe(expected);
			finish(counted);
		}
		const asked = begin();
		handle.encode(asked, tally);
		const named = send(island, "probe_name", asked);
		expect(string.decode(named)).toBe("apples");
		// What the island lends is where the value it holds is.
		expect(handle.decode(named).address).toBe(tally.address);
		finish(named);
	});

	it("is given back to the island, which drops it", async () => {
		const island = await probe();
		const made = begin();
		string.encode(made, "pears");
		const tally = handle.decode(send(island, "probe_tally", made));
		const writer = begin();
		handle.encode(writer, tally);
		const { output } = written(() => {
			const answer = send(island, "probe_finish", writer);
			expect(u32.decode(answer)).toBe(0);
			finish(answer);
		});
		expect(output).toBe("pears dropped at 0\n0 each\n");
	});

	it("is dropped by the island when the program lets go of it", async () => {
		const island = await probe();
		const made = begin();
		string.encode(made, "plums");
		const tally = handle.decode(send(island, "probe_tally", made));
		const { output } = written(() => release(island, "probe_release_tally", tally));
		expect(output).toBe("plums dropped at 0\n0 each\n");
	});

	it("of a `Copy` type is copied into a place of its own, which a change to another never reaches", async () => {
		const island = await probe();
		const made = begin();
		u32.encode(made, 7);
		const answer = send(island, "probe_mark", made);
		const mark = copiedHandle(island, "probe_release_mark").decode(answer);
		finish(answer);
		expect(mark).toBeInstanceOf(Handle);
		const copy = copyHandle(island, "probe_copy_mark", "probe_release_mark", mark);
		expect(copy.address).not.toBe(mark.address);
		const asked = (export_: string, held: Handle): number => {
			const writer = begin();
			handle.encode(writer, held);
			const counted = send(island, export_, writer);
			const value = u32.decode(counted);
			finish(counted);
			return value;
		};
		expect(asked("probe_bump_mark", copy)).toBe(8);
		expect(asked("probe_mark_value", mark)).toBe(7);
		// A copy lent by value is read where the program keeps holding it.
		expect(asked("probe_mark_value", copy)).toBe(8);
		expect(asked("probe_mark_value", copy)).toBe(8);
	});

	it("panics where it is dropped when its destructor panics, and the island goes on", async () => {
		const island = await probe();
		const made = begin();
		string.encode(made, "brittle");
		const brittle = handle.decode(send(island, "probe_tally", made));
		let error: unknown;
		const { output } = written(() => {
			error = thrown(() => release(island, "probe_release_tally", brittle));
		});
		expect(output).toBe("brittle dropped at 0\n");
		expect(error).toBeInstanceOf(RustPanic);
		expect(error).toHaveProperty("message", "attempt to divide by zero");
		const again = begin();
		string.encode(again, "after");
		expect(handle.decode(send(island, "probe_tally", again))).toBeInstanceOf(Handle);
	});

	it("in a row is lent where the row's elements are, read there and changed in place", async () => {
		const island = await probe();
		const made = begin();
		ownedVec(string).encode(made, ["figs", "limes", "dates"]);
		const answer = send(island, "probe_counts", made);
		const row = handle.decode(answer);
		const elements = handleElements.decode(answer);
		finish(answer);
		expect(elements).toBeInstanceOf(HandleElements);
		expect(elements.length).toBe(3n);
		const lent = (export_: string): ReturnType<typeof send> => {
			const writer = begin();
			handleElements.encode(writer, elements);
			return send(island, export_, writer);
		};
		for (const expected of [3, 6]) {
			const counted = lent("probe_count_each");
			expect(u32.decode(counted)).toBe(expected);
			finish(counted);
		}
		const read = lent("probe_read_counts");
		expect(ownedVec(string).decode(read)).toEqual(["figs 2", "limes 2", "dates 2"]);
		// What the island lends of the slice is where those elements are in it.
		const rest = handleElements.decode(read);
		finish(read);
		expect(rest.length).toBe(2n);
		expect(rest.start > elements.start).toBe(true);
		const { output } = written(() => release(island, "probe_release_counts", row));
		expect(output).toBe("");
	});

	it("is held by its address and its pointer's metadata where only that knows its size", async () => {
		const island = await probe();
		const made = begin();
		string.encode(made, "island");
		const answer = send(island, "probe_spell", made);
		const spelled = wideHandle.decode(answer);
		finish(answer);
		expect(spelled).toBeInstanceOf(WideHandle);
		expect(spelled.extent).toBe(6n);
		const asked = begin();
		wideHandle.encode(asked, spelled);
		const read = send(island, "probe_spelled", asked);
		expect(string.decode(read)).toBe("island");
		finish(read);
		const { output } = written(() => release(island, "probe_release_spelled", spelled));
		expect(output).toBe("spelled 6 dropped\n");
	});
});
