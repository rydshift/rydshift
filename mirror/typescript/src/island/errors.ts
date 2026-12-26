// What crosses to an island of the errors of I/O and text, and of an error trait object it gives
// back a reference to. An `io::Error` is a byte that says which it is, then what it holds: 0, the
// operating system's code; 1, its kind; 2, its kind and the library's message; 3, its kind and the
// text of a payload made from text; 4, its kind and the handle of a payload of the program's,
// which the island holds through its host (`host-errors.ts`); 5, its kind and the address of a
// payload the island keeps, which the program holds by that address, and which the island
// follows with the payload's size and alignment as it gives one back. A reference to one the island
// gives back keeps its payload where it is: 6, its kind and the address of a reference to the
// island's payload, which the island keeps until nothing holds it, with the payload's size and
// alignment; 7, its kind and the handle of a payload of the program's, read where it is. A payload
// of a type of the island's crate that the program made an error object of crosses as its value,
// 8: from the program, its kind, its handle, as 4's, the identity of its type and its value's
// bytes after their length, which an island that holds the type reads in place of the handle;
// from the island, which gives one only where the program holds its type, its kind, the identity
// and the value. A kind is its name.

import { FmtError, type FmtResult, type Formatter } from "../fmt/fmt.ts";
import { type ErrorKind, IoError, isErrorKind, STRING_ERROR } from "../io/error.ts";
import { DROP_GLUE, type Dyn, type ErrorVtable } from "../lang/dyn.ts";
import type { Option } from "../option/option.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { FromUtf8Error, fromUtf8 } from "../str/utf8-error.ts";
import { u8 } from "./codec.ts";
import { formatted, formatter } from "./format.ts";
import { held, lend, takeBack } from "./host-errors.ts";
import { begin, call, collected, entryName, type Island, send } from "./island.ts";
import { errorCopy, payloadCopy } from "./registered.ts";
import { finish, type Reader, readI32, readU64, readU8, type Wire, type Writer, writeBytes, writeI32, writeLength, writeU64, writeU8, within, written } from "./wire.ts";
import { ownedVec } from "./runs.ts";
import { text } from "./text-wire.ts";

/** A payload, or the source of one, that an island keeps and the program holds by its address. */
class Kept {
	constructor(
		readonly island: Island,
		readonly address: bigint,
	) {}
}

/**
 * The layout of an error the island keeps, which `size_of_val` and `align_of_val` read: its size
 * and alignment there. What else a layout says is of a type the program never names.
 */
function keptLayout(size: bigint, align: bigint): SortLayout {
	return {
		size: size <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(size) : size,
		align: Number(align),
		copy: false,
		freeze: false,
		dropFree: false,
		name: "dyn core::error::Error",
		identity: null,
	};
}

/** An error `island` keeps, as it says where: its address, then its size and alignment. */
function keptAt(island: Island, reader: Reader): { kept: Kept; layout: SortLayout } {
	const address = readU64(reader);
	const size = readU64(reader);
	return { kept: new Kept(island, address), layout: keptLayout(size, readU64(reader)) };
}

/** The error `island` keeps where `reader` says, as an object of `vtable`. */
function keptObject(island: Island, reader: Reader, vtable: ErrorVtable): Dyn<ErrorVtable> {
	const { kept, layout } = keptAt(island, reader);
	return { data: kept, vtable, layout };
}

/** Formats `kept` as the island formats it, by `formatter`'s options, where `formatter` writes. */
function formatKept(kept: unknown, debug: boolean, into: Formatter): FmtResult {
	if (!(kept instanceof Kept)) throw new Error("an error an island keeps was formatted without its address");
	const writer = begin();
	writeU64(writer, kept.address);
	writeU8(writer, debug ? 1 : 0);
	formatter.encode(writer, into);
	const reader = send(kept.island, entryName(kept.island, "error_format"), writer);
	if (readU8(reader) === 1) {
		finish(reader);
		return { ok: false, error: new FmtError() };
	}
	const written = text.decode(reader);
	finish(reader);
	return formatted(into, written);
}

/** The source of `kept`, which the island keeps for as long as the program holds it. */
function sourceOfKept(kept: unknown): Option<Dyn<ErrorVtable>> {
	if (!(kept instanceof Kept)) throw new Error("an error an island keeps was asked for its source without its address");
	const writer = begin();
	writeU64(writer, kept.address);
	const reader = send(kept.island, entryName(kept.island, "error_source"), writer);
	if (readU8(reader) === 0) {
		finish(reader);
		return null;
	}
	const source = shown(kept.island, reader);
	finish(reader);
	return source;
}

/** The deprecated description of `kept`, as the island gives it. */
function descriptionOfKept(kept: unknown): string {
	if (!(kept instanceof Kept)) throw new Error("an error an island keeps was asked for its description without its address");
	const writer = begin();
	writeU64(writer, kept.address);
	const reader = send(kept.island, entryName(kept.island, "error_description"), writer);
	const description = text.decode(reader);
	finish(reader);
	return description;
}

/** The deprecated cause of `kept`, which the island keeps for as long as the program holds it. */
function causeOfKept(kept: unknown): Option<Dyn<ErrorVtable>> {
	if (!(kept instanceof Kept)) throw new Error("an error an island keeps was asked for its cause without its address");
	const writer = begin();
	writeU64(writer, kept.address);
	const reader = send(kept.island, entryName(kept.island, "error_cause"), writer);
	if (readU8(reader) === 0) {
		finish(reader);
		return null;
	}
	const cause = shown(kept.island, reader);
	finish(reader);
	return cause;
}

/** Lets go of the error the island keeps for `kept`. */
function release(kept: Kept): undefined {
	call(kept.island, entryName(kept.island, "error_release"), kept.address);
	return undefined;
}

const KEPT_ERROR = { source: sourceOfKept, description: descriptionOfKept, cause: causeOfKept };

const SHOWN: ErrorVtable = {
	...KEPT_ERROR,
	Error: KEPT_ERROR,
	Debug: { fmt: (kept, into) => formatKept(kept, true, into) },
	Display: { fmt: (kept, into) => formatKept(kept, false, into) },
};

/** The vtable of a payload the island keeps, which the program owns: dropping it drops the payload. */
const OWNED: ErrorVtable = {
	...SHOWN,
	[DROP_GLUE]: (kept: never) => release(kept),
};

/**
 * A reference the island gave back is to an error that lives as long as what it borrows from,
 * which the program drops no part of: the slot the island keeps for it is let go of once the
 * program holds the reference no longer.
 */
const unshown = new FinalizationRegistry<Kept>((kept) => {
	collected(kept.island, entryName(kept.island, "error_release"), kept.address);
});

function shown(island: Island, reader: Reader): Dyn<ErrorVtable> {
	const { kept, layout } = keptAt(island, reader);
	const object = { data: kept, vtable: SHOWN, layout };
	unshown.register(object, kept);
	return object;
}

function kindOf(name: string): ErrorKind {
	if (!isErrorKind(name)) throw new Error(`the island named no kind of an I/O error: ${name}`);
	return name;
}

const kinds: Wire<ErrorKind> = {
	encode: text.encode,
	decode: (reader) => kindOf(text.decode(reader)),
};

/** An `io::Error` that crosses to `island`, whose host holds the payloads of the program's it is handed. */
/**
 * Lends `error` to `island` for the call `writer` writes, which its answer may refer to. Handed
 * over, it is lent no further: the island's copy of the cell it is in keeps the handle it has.
 */
function lent(island: Island, writer: Writer, error: Dyn<ErrorVtable>): bigint {
	if (writer.handing) return 0n;
	const handle = lend(island.instance.host.errors, error);
	writer.lentErrors.set(handle, error);
	return handle;
}

export function islandIoError(island: Island): Wire<IoError> {
	return {
		encode(writer, value) {
			const repr = value.repr;
			switch (repr.tag) {
				case "Os":
					writeU8(writer, 0);
					writeI32(writer, repr.code);
					return;
				case "Kind":
					writeU8(writer, 1);
					kinds.encode(writer, repr.kind);
					return;
				case "SimpleMessage":
					writeU8(writer, 2);
					kinds.encode(writer, repr.kind);
					text.encode(writer, repr.message);
					return;
				case "Custom": {
					writer.parts += 1;
					const { data, vtable } = repr.error;
					if (vtable === STRING_ERROR && typeof data === "string") {
						writeU8(writer, 3);
						kinds.encode(writer, repr.kind);
						text.encode(writer, data);
						return;
					}
					// A payload this crate's support keeps goes back to it. One another crate's keeps,
					// in a slot of that crate's type, is the program's to this one, as any.
					if (data instanceof Kept && data.island.instance === island.instance && data.island.key === island.key) {
						writeU8(writer, 5);
						kinds.encode(writer, repr.kind);
						writeU64(writer, data.address);
						return;
					}
					const copied = payloadCopy(repr.error);
					if (copied === undefined) {
						writeU8(writer, 4);
						kinds.encode(writer, repr.kind);
						writeU64(writer, lent(island, writer, repr.error));
						return;
					}
					writeU8(writer, 8);
					kinds.encode(writer, repr.kind);
					writeU64(writer, lent(island, writer, repr.error));
					text.encode(writer, copied.identity);
					const value = within(writer);
					copied.copy.wire.encode(value, data);
					writeLength(writer, value.length);
					writeBytes(writer, written(value));
					return;
				}
			}
		},
		decode(reader) {
			const tag = u8.decode(reader);
			if (tag > 2) reader.parts += 1;
			if (tag === 0) return new IoError({ tag: "Os", code: readI32(reader) });
			if (tag === 1) return new IoError({ tag: "Kind", kind: kinds.decode(reader) });
			if (tag === 2) return new IoError({ tag: "SimpleMessage", kind: kinds.decode(reader), message: text.decode(reader) });
			if (tag === 4) {
				const kind = kinds.decode(reader);
				return new IoError({ tag: "Custom", kind, error: takeBack(island.instance.host.errors, readU64(reader)) });
			}
			if (tag === 5) {
				const kind = kinds.decode(reader);
				return new IoError({ tag: "Custom", kind, error: keptObject(island, reader, OWNED) });
			}
			// A reference the island gave back: its payload stays where it is, the island's held by
			// a reference it keeps until nothing holds this, the program's read where it is.
			if (tag === 6) {
				const kind = kinds.decode(reader);
				return new IoError({ tag: "Custom", kind, error: shown(island, reader) });
			}
			if (tag === 7) {
				const kind = kinds.decode(reader);
				const handle = readU64(reader);
				const error = reader.lent.lentErrors.get(handle) ?? held(island.instance.host.errors, handle);
				return new IoError({ tag: "Custom", kind, error });
			}
			if (tag === 8) {
				const kind = kinds.decode(reader);
				const identity = text.decode(reader);
				const copy = errorCopy(identity);
				if (copy === undefined) throw new Error(`the island gave the payload of an \`io::Error\` as a value of a type the program made no error of (${identity})`);
				return new IoError({ tag: "Custom", kind, error: { data: copy.wire.decode(reader), vtable: copy.vtable, layout: copy.layout } });
			}
			throw new Error(`the island gave an \`io::Error\` of no form it has (${tag})`);
		},
	};
}

/**
 * A reference to an error trait object: one `island` keeps, which it gives back, or the
 * program's, which the program answers and lends `island` by a handle.
 */
export function islandErrorObject(island: Island): Wire<Dyn<ErrorVtable>> {
	return {
		encode(writer, value) {
			// An error this crate's support keeps goes back to it where it is.
			const { data } = value;
			if (data instanceof Kept && data.island.instance === island.instance && data.island.key === island.key) {
				writeU8(writer, 0);
				writeU64(writer, data.address);
				return;
			}
			writeU8(writer, 1);
			writeU64(writer, lent(island, writer, value));
		},
		decode: (reader) => shown(island, reader),
	};
}

const bytes = ownedVec(u8);

/** Text that is not UTF-8, which crosses as its bytes, the vector it holds them in. */
export const islandFromUtf8Error: Wire<FromUtf8Error> = {
	encode(writer, value) {
		bytes.encode(writer, value.bytes);
	},
	decode(reader) {
		const made = fromUtf8(bytes.decode(reader));
		if (made.ok) throw new Error("the island gave UTF-8 as the bytes of an error of text that is not");
		return made.error;
	},
};
