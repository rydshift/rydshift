import { describe, expect, it } from "vitest";
import { OnceCell } from "../src/cell/once.ts";
import { i64, u32, u8 } from "../src/island/codec.ts";
import { linkedAtomic, linkedMutex, linkedOnce, linkedRwLock } from "../src/island/sync-cells.ts";
import { finish, Reader, type Wire, Writer, written } from "../src/island/wire.ts";
import { I64 } from "../src/num/integer/index.ts";
import { newAtomic } from "../src/sync/atomic/atomic.ts";
import { Mutex, RwLock } from "../src/sync/sync.ts";
import { probe } from "./island-probe.ts";

/** The bytes `value` moves as, and what is read of them. */
function moved<T>(wire: Wire<T>, value: T): { bytes: number[]; read: T } {
	const writer = new Writer();
	wire.encode(writer, value);
	const bytes = Array.from(written(writer));
	const reader = new Reader(written(writer).slice());
	const read = wire.decode(reader);
	finish(reader);
	return { bytes, read };
}

const NUMBER = [0, 0, 0, 0, 0, 0, 0, 0];

describe("atomics, once cells and locks that move", () => {
	it("moves an atomic as its value", async () => {
		const wire = linkedAtomic(await probe(), i64, (value: bigint) => newAtomic(value, I64));
		const { bytes, read } = moved(wire, newAtomic(-2n, I64));
		expect(bytes).toStrictEqual([...NUMBER, 254, 255, 255, 255, 255, 255, 255, 255]);
		expect(read.value).toBe(-2n);
	});

	it("moves a once cell as whether it holds a value, then the value", async () => {
		const wire = linkedOnce(await probe(), u8, "lock");
		const full = moved(wire, new OnceCell({ full: true, value: 6 }, "lock"));
		expect(full.bytes).toStrictEqual([...NUMBER, 1, 6]);
		expect(full.read.slot).toStrictEqual({ full: true, value: 6 });
		expect(full.read.kind).toBe("lock");
		const empty = moved(wire, new OnceCell<number>({ full: false }, "lock"));
		expect(empty.bytes).toStrictEqual([...NUMBER, 0]);
		expect(empty.read.slot).toStrictEqual({ full: false });
	});

	it("moves a mutex as whether a leaked guard holds it, whether it is poisoned, then its value", async () => {
		const wire = linkedMutex(await probe(), u32);
		const lock = new Mutex(9);
		lock.poisoned = true;
		const poisoned = moved(wire, lock);
		expect(poisoned.bytes).toStrictEqual([...NUMBER, 0, 1, 9, 0, 0, 0]);
		expect(poisoned.read.poisoned).toBe(true);
		expect(poisoned.read.locked).toBe(false);
		lock.locked = true;
		lock.poisoned = false;
		const locked = moved(wire, lock);
		expect(locked.bytes).toStrictEqual([...NUMBER, 1, 0, 9, 0, 0, 0]);
		expect(locked.read.locked).toBe(true);
		expect(locked.read.value).toBe(9);
	});

	it("moves a RwLock as how leaked guards hold it", async () => {
		const wire = linkedRwLock(await probe(), u8);
		const read = new RwLock(5);
		read.readers = 2;
		const reading = moved(wire, read);
		expect(reading.bytes).toStrictEqual([...NUMBER, 1, 0, 5]);
		expect(reading.read.readers).toBeGreaterThan(0);
		expect(reading.read.writing).toBe(false);
		const exclusive = new RwLock(5);
		exclusive.writing = true;
		const writing = moved(wire, exclusive);
		expect(writing.bytes).toStrictEqual([...NUMBER, 255, 0, 5]);
		expect(writing.read.writing).toBe(true);
	});
});
