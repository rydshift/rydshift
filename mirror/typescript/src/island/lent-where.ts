// Where what an island lends a method of the program's lies, which it writes before what it lends in a
// program that reads addresses: the address, and the size and the alignment of the value or of each
// element of the slice.
import { fixedPlace, placePart } from "../lang/address.ts";
import { isRef } from "../lang/ref.ts";
import { laidOut, placed } from "../ptr/ptr.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import type { Codec } from "./codec.ts";
import { type Reader, readU64 } from "./wire.ts";

/** The value `codec` reads of what is lent, where it lies: its `Ref`, or the object it is. */
export function lentWhere<T>(reader: Reader, codec: Pick<Codec<T>, "decode">): T;
export function lentWhere(reader: Reader, codec: Pick<Codec<unknown>, "decode">): unknown {
	const place = fixedPlace(readU64(reader));
	readU64(reader);
	readU64(reader);
	const value = codec.decode(reader);
	if (isRef(value)) return placed(value, place);
	if (typeof value === "object" && value !== null) placePart(value, place);
	return value;
}

/** The slice `codec` reads of what is lent, its elements laid out where they lie. */
export function lentRowWhere<T>(reader: Reader, codec: Pick<Codec<T>, "decode">): T;
export function lentRowWhere(reader: Reader, codec: Pick<Codec<unknown>, "decode">): unknown {
	const place = fixedPlace(readU64(reader));
	const size = readU64(reader);
	const align = readU64(reader);
	const row = codec.decode(reader);
	return Array.isArray(row) || row instanceof SliceMut ? laidOut(row, size, align, place) : row;
}
