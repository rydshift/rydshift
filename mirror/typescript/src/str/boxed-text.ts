// A `Box<str>` of a crate that reads where text lies: a cell of the text, which lies in a buffer of
// exactly its bytes, as Rust's box keeps no spare room. A box made of a string's buffer lies where
// that buffer did, and a string made of a box's buffer where the box's text did.
import type { Cow } from "../borrow/cow.ts";
import { danglingAt, PlaceAddress, placePart, reserved } from "../lang/address.ts";
import { cell, type Ref } from "../lang/ref.ts";
import type { Clone } from "../lang/traits.ts";
import { bufferPlace } from "../string/buffer.ts";
import { RustString, StringBuffer } from "../string/rust-string.ts";
import { textLength } from "./utf8.ts";

/** A box of `text` in a buffer of its own of exactly its bytes, or dangling where it has none. */
export function boxedText(text: string | Ref<string>): Ref<string> {
	const value = typeof text === "string" ? text : text.v;
	const made = cell(value);
	const length = BigInt(textLength(value));
	if (length === 0n) danglingAt(made, 1n);
	else reserved(made, length);
	return made;
}

/**
 * `into_boxed_str`: the string's buffer, shrunk to its text. One with spare room moves, as a string's
 * `shrink_to_fit` does (`string/buffer.ts`), and an empty one lets go of its buffer and dangles.
 */
export function placedIntoBoxedStr(string: RustString | string): Ref<string> {
	if (typeof string === "string" || string.len === 0 || string.cap !== string.len) {
		return boxedText(typeof string === "string" ? string : string.text);
	}
	const made = cell(string.text);
	placePart(made, bufferPlace(string));
	return made;
}

/** `<str>::into_string` and `String::from` of a box: a string of the box's buffer, where it lies. */
export function placedIntoString(boxed: Ref<string>): RustString {
	const length = textLength(boxed.v);
	const made = new RustString(boxed.v, length, length);
	if (length === 0) return made;
	const storage = {};
	placePart(storage, new PlaceAddress(boxed, 0n));
	const buffer = new StringBuffer();
	buffer.storage = storage;
	buffer.cap = length;
	made.buffer = buffer;
	return made;
}

/** `Box<str>::from` of a `Cow`: the buffer of the string it owns, or a box of the text it borrows. */
export function boxedOfCow(cow: Cow<Ref<string> | string, RustString | string>): Ref<string> {
	return cow.tag === "Owned" ? placedIntoBoxedStr(cow[0]) : boxedText(cow[0]);
}

/** `Clone` of a box of text: a box of its own of the same text. */
export const BoxedTextClone = {
	clone: (boxed: Ref<string>): Ref<string> => boxedText(boxed.v),
} satisfies Clone<Ref<string>>;
