// What a call lends an island to change inside another value, each behind a mutable reference: it
// is written as what it refers to, and what the island leaves of it is read back into the place
// the reference names after the call, last written first, as what borrows another was read after it.

import { assignInPlace, derefPlace, type Ref } from "../lang/ref.ts";
import { adopt } from "../vec/capacity.ts";
import { arrayOf, type Slice, set } from "../vec/indexing.ts";
import { type Change, moved, type Reader, type Wire, type Writer } from "./wire.ts";

/** A mutable reference is given back by the place it names, never by its bytes. */
function unread(): never {
	throw new Error("the island gave the bytes of a mutable reference");
}

/** `codec` of what a reference refers to, read back by what `back` does with it. */
function lentToChange<Lent, Held, Input>(
	codec: Wire<Held, Input>,
	held: (lent: Lent) => Input,
	back: (lent: Lent, left: Held) => void,
): Wire<Lent> {
	return {
		encode(writer, lent) {
			moved(writer, () => codec.encode(writer, held(lent)));
			writer.changes.push((reader) => back(lent, codec.decode(reader)));
		},
		decode: unread,
	};
}

/** A reference that holds the place of a value. */
export function changing<T>(codec: Wire<T>): Wire<Ref<T>> {
	return lentToChange(codec, (lent) => lent.v, (lent, left) => { lent.v = left; });
}

/** A reference that is the object it refers to, or that generic code made of the object's place. */
export function changingObject<T extends object>(codec: Wire<T>): Wire<T> {
	return lentToChange(codec, derefPlace, (lent, left) => { assignInPlace(derefPlace(lent), left); });
}

/** A reference to a vector, which keeps its capacity beside it. */
export function changingVec<T>(codec: Wire<T[]>): Wire<T[]> {
	return lentToChange(codec, derefPlace, (lent, left) => { adopt(derefPlace(lent), left); });
}

/** A slice, whose elements are changed where they are. */
export function changingSlice<T>(codec: Wire<T[], Slice<T>>): Wire<Slice<T>> {
	return lentToChange(codec, (lent) => arrayOf(lent), (lent, left) => {
		left.forEach((element, index) => set(lent, index, element));
	});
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
