// What a call lends an island to change inside another value, each behind a mutable reference: it
// is written as what it refers to, and what the island leaves of it is read back into the place
// the reference names after the call, last written first, as what borrows another was read after it.
// One a cell holds crosses as its place instead: its number, whether the program waits for it
// among the news, then what is there. The island writes it back with the number as the cell's
// value comes back, or among the news where the cell moved (`cells/referred.rs` of the codec).

import { assignInPlace, derefPlace, ref, type Ref } from "../lang/ref.ts";
import { adopt } from "../vec/capacity.ts";
import { arrayOf, type Slice, set } from "../vec/indexing.ts";
import { type Cells, cellsOf, numberOf } from "./cells.ts";
import { goesHome } from "./going-home.ts";
import { type Change, moved, type Reader, readU64, readU8, type Wire, type Writer, writeU64, writeU8 } from "./wire.ts";

/** The numbers of the island's places have this bit set. */
const ISLAND_PLACE = 1n << 63n;

/** A place a cell's mutable reference refers to, and what puts a value there. */
class Place<Lent, Held> {
	constructor(readonly lent: Lent, readonly back: (lent: Lent, left: Held) => void) {}
}

/** The places of each island's crate, by number, and the number of each, by what refers to it. */
const PLACES = new WeakMap<Cells, { byNumber: Map<bigint, object>; numbers: WeakMap<object, bigint> }>();

function placesOf(cells: Cells): { byNumber: Map<bigint, object>; numbers: WeakMap<object, bigint> } {
	const known = PLACES.get(cells);
	if (known !== undefined) return known;
	const made = { byNumber: new Map<bigint, object>(), numbers: new WeakMap<object, bigint>() };
	PLACES.set(cells, made);
	return made;
}

/** A mutable reference is given back by the place it names, never by its bytes. */
function unread(): never {
	throw new Error("the island gave the bytes of a mutable reference");
}

/**
 * `codec` of what a reference refers to, read back by what `back` does with it. `place` is the
 * place it refers to, which a reference the function gives back into it is found in; `made` makes
 * one of a place of the island's that a cell holds.
 */
function lentToChange<Lent extends object, Held, Input>(
	codec: Wire<Held, Input>,
	held: (lent: Lent) => Input,
	back: (lent: Lent, left: Held) => void,
	place: (lent: Lent) => Ref<unknown>,
	made: (left: Held) => Lent,
): Wire<Lent> {
	return {
		encode(writer, lent) {
			if (writer.cell !== undefined) {
				const { island, moving } = writer.cell;
				const cells = cellsOf(island);
				const places = placesOf(cells);
				let number = places.numbers.get(lent);
				// The place of a cell that moves comes home among the news as the call is over.
				if (moving) {
					number = goesHome(island, writer, (reader) => {
						const outer = reader.cell;
						reader.cell = island;
						try {
							back(lent, codec.decode(reader));
						} finally {
							reader.cell = outer;
						}
					});
				} else {
					number ??= numberOf(cells);
					writeU64(writer, number);
				}
				places.numbers.set(lent, number);
				places.byNumber.set(number, new Place(lent, back));
				writeU8(writer, moving ? 1 : 0);
				return codec.encode(writer, held(lent));
			}
			moved(writer, () => codec.encode(writer, held(lent)));
			writer.changes.push((reader) => back(lent, codec.decode(reader)));
			// Where a reference the function gives back into it is found.
			writer.lent.push({ place: place(lent), wire: codec });
		},
		decode(reader) {
			if (reader.cell === undefined) return unread();
			const places = placesOf(cellsOf(reader.cell));
			const number = readU64(reader);
			if (readU8(reader) !== 0) throw new Error("an island wrote a place of a cell as one the program waits for");
			const left = codec.decode(reader);
			const known = places.byNumber.get(number);
			if (known instanceof Place) {
				known.back(known.lent, left);
				return known.lent;
			}
			if ((number & ISLAND_PLACE) === 0n) throw new Error("an island wrote a place of the program it was never lent");
			// A place of the island's, which goes back there by its number.
			const fresh = made(left);
			places.byNumber.set(number, new Place(fresh, back));
			places.numbers.set(fresh, number);
			return fresh;
		},
	};
}

/** A reference that holds the place of a value. */
export function changing<T>(codec: Wire<T>): Wire<Ref<T>> {
	return lentToChange(codec, (lent) => lent.v, (lent, left) => { lent.v = left; }, (lent) => lent, (left) => {
		let held = left;
		return ref(() => held, (value: T) => { held = value; });
	});
}

/** A reference that is the object it refers to, or that generic code made of the object's place. */
export function changingObject<T extends object>(codec: Wire<T>): Wire<T> {
	const back = (lent: T, left: T): undefined => { assignInPlace(derefPlace(lent), left); };
	return lentToChange(codec, derefPlace, back, (lent) => ref(() => derefPlace(lent), (left: T) => back(lent, left)), (left) => left);
}

/**
 * A reference to a value that stays in the island, which changes there: its handle crosses alone,
 * and in a cell with the place that holds it, which the handle the island gives back is put in.
 */
export function changingKept<T extends object>(codec: Wire<T>): Wire<T> {
	const placed = changingObject(codec);
	return {
		encode(writer, lent) {
			return writer.cell === undefined ? codec.encode(writer, lent) : placed.encode(writer, lent);
		},
		decode(reader) {
			return reader.cell === undefined ? codec.decode(reader) : placed.decode(reader);
		},
	};
}

/** A reference to a vector, which keeps its capacity beside it. */
export function changingVec<T>(codec: Wire<T[]>): Wire<T[]> {
	const back = (lent: T[], left: T[]): undefined => { adopt(derefPlace(lent), left); };
	return lentToChange(codec, derefPlace, back, (lent) => ref(() => derefPlace(lent), (left: T[]) => back(lent, left)), (left) => left);
}

/** A slice, whose elements are changed where they are. */
export function changingSlice<T>(codec: Wire<T[], Slice<T>>): Wire<Slice<T>> {
	const back = (lent: Slice<T>, left: readonly T[]): undefined => {
		left.forEach((element, index) => set(lent, index, element));
	};
	return lentToChange(codec, (lent) => arrayOf(lent), back, (lent) =>
		ref(() => lent, (left: Slice<T>) => back(lent, arrayOf(left))), (left) => left);
}

/** What the parameter just written lends to change, read back after the call by `changed`. */
export function changes(writer: Writer): Change[] {
	const recorded = writer.changes;
	writer.changes = [];
	return recorded;
}

/** Reads back what a parameter lent to change. */
export function changed(recorded: Change[], reader: Reader): undefined {
	for (const change of recorded.toReversed()) change(reader);
}
