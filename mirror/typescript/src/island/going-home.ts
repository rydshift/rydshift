// A value the program lends an island to change, which the values the call gives may borrow: the
// island keeps it until the last of them is gone, and sends what it holds then home among the news
// of its cells, under the number the program wrote before it (`kept.rs` of the island's codec). The
// program cannot reach the value before then, as Rust's borrow of it lasts as long.

import { cellsOf } from "./cells.ts";
import { changed } from "./changing.ts";
import type { Island } from "./island.ts";
import { type Change, lentPlaces, type Reader, writeU64, type Writer } from "./wire.ts";

/**
 * Names the value about to be written to `writer`, whose changes `back` reads when they go home:
 * the number it is named by.
 */
export function goesHome(island: Island, writer: Writer, back: (reader: Reader) => undefined): bigint {
	const number = homeNamed(island, writer);
	awaited(island, number, back);
	return number;
}

/** The number the value about to be written to `writer` is named by, whose changes go home. */
export function homeNamed(island: Island, writer: Writer): bigint {
	const cells = cellsOf(island);
	const number = cells.next;
	cells.next += 1n;
	writeU64(writer, number);
	cells.lentBeside.set(number, lentPlaces(writer));
	return number;
}

/** Has `recorded`, what the value named `number` lent to change, read back when it goes home. */
export function changesGoHome(island: Island, number: bigint, recorded: Change[]): undefined {
	awaited(island, number, (reader) => changed(recorded, reader));
}

/** Has `back` read what the value named `number` left when it goes home. */
function awaited(island: Island, number: bigint, back: (reader: Reader) => undefined): undefined {
	const cells = cellsOf(island);
	const going = {
		number,
		cells,
		live: true,
		loaned: true,
		home(reader: Reader): undefined {
			cells.going.delete(going);
			back(reader);
		},
	};
	// Held here until it comes home, as nothing else of the program's holds it.
	cells.going.add(going);
	cells.numbered.set(number, new WeakRef(going));
	cells.lent += 1;
}
