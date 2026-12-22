// Where a string's buffer lies, for a program that reads the address of text: storage as large as
// its capacity, and other storage once the string grows or shrinks its capacity, as Rust's moves when
// it reallocates; a string of no capacity lies at the alignment of a byte, as Rust's dangling one.
import { fixedPlace, PlaceAddress, reserved } from "../lang/address.ts";
import { RustString, StringBuffer } from "./rust-string.ts";

/** Where the buffer of `owner` lies: where it last did, unless its capacity has changed since. */
export function bufferPlace(owner: RustString): PlaceAddress {
	if (owner.cap === 0) return fixedPlace(1n);
	owner.buffer ??= new StringBuffer();
	const known = owner.buffer.storage;
	if (known !== undefined && owner.buffer.cap === owner.cap) return new PlaceAddress(known, 0n);
	const storage = {};
	reserved(storage, BigInt(owner.cap));
	owner.buffer.storage = storage;
	owner.buffer.cap = owner.cap;
	return new PlaceAddress(storage, 0n);
}
