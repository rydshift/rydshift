import { describe, expect, it } from "vitest";
import { givenBufReader, givenChain, givenCursor, givenTake } from "../src/borrow/kept-io.ts";
import { newBufReader } from "../src/io/buffered/reader.ts";
import { Chain, Take } from "../src/io/read/adapters.ts";
import { cursorNew } from "../src/io/read/readers.ts";

/** A value as generic code holds it, and as the caller does: the caller's is one of its own. */
type Held = { readonly count: number };
type Given = Held & { readonly given: true };

const given = (held: Held): Given => ({ count: held.count, given: true });

describe("what a call gives back inside a cursor or a reader's adapter, made the caller's in place", () => {
	it("makes what a cursor holds, and keeps where it reads from", () => {
		const cursor = cursorNew<Held>({ count: 1 });
		cursor.pos = 3n;
		const remade = givenCursor(cursor, given);
		expect(remade).toBe(cursor);
		expect(remade.inner).toEqual({ count: 1, given: true });
		expect(remade.pos).toBe(3n);
	});

	it("makes the reader a take reads, and keeps its limit", () => {
		const take = new Take<Held>({ count: 2 }, 8n, 5n);
		const remade = givenTake(take, given);
		expect(remade).toBe(take);
		expect(remade.inner).toEqual({ count: 2, given: true });
		expect(remade.limit).toBe(5n);
	});

	it("makes each reader of a chain by its own maker", () => {
		const chain = new Chain<Held, Held>({ count: 3 }, { count: 4 }, true);
		const remade = givenChain(chain, given, (held: Held) => held);
		expect(remade).toBe(chain);
		expect(remade.first).toEqual({ count: 3, given: true });
		expect(remade.second).toEqual({ count: 4 });
		expect(remade.doneFirst).toBe(true);
	});

	it("makes the reader a buffered reader reads, and keeps what it read ahead", () => {
		const reader = newBufReader<Held>({ count: 5 });
		reader.filled = 2;
		const remade = givenBufReader(reader, given);
		expect(remade).toBe(reader);
		expect(remade.inner).toEqual({ count: 5, given: true });
		expect(remade.filled).toBe(2);
	});
});
