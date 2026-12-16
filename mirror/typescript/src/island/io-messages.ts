// The codecs of the library's readers and writers a worker's message carries: a cursor, as what
// it holds and its place; a `SeekFrom`; `io::empty`, `io::repeat` and `io::sink`; `Take` and
// `Chain`, as what they read and where they are in it; and an `io::Error` and a file's lock's
// error, as what they hold.
import { Chain, Take } from "../io/read/adapters.ts";
import type { SeekFrom } from "../io/read/defaults.ts";
import { Cursor, Empty, Repeat, Sink } from "../io/read/readers.ts";
import type { TryLockError } from "../fs/file.ts";
import { type ErrorKind, IoError } from "../io/error.ts";
import type { Dyn, ErrorVtable } from "../lang/dyn.ts";
import { panic } from "../lang/panic.ts";
import { dynObject } from "./registered.ts";
import { of, readI32, readU64, readU8, readVariant, type Wire, writeI32, writeU64, writeU8, writeVariant } from "./wire.ts";
import { text } from "./text-wire.ts";

export function cursor<T>(held: Wire<T>): Wire<Cursor<T>> {
	return {
		encode(writer, value) {
			held.encode(writer, value.inner);
			writeU64(writer, value.pos);
		},
		decode(reader) {
			const inner = held.decode(reader);
			return new Cursor(inner, readU64(reader));
		},
	};
}

const SEEK_TAGS = ["Start", "End", "Current"] as const;

/** A `SeekFrom`: its variant, and its offset's 64 bits. */
export const seekFrom: Wire<SeekFrom> = {
	encode(writer, value) {
		writeVariant(writer, SEEK_TAGS.indexOf(value.tag));
		writeU64(writer, BigInt.asUintN(64, BigInt(value[0])));
	},
	decode(reader) {
		const variant = readVariant(reader);
		const bits = readU64(reader);
		if (variant === 0) return { tag: "Start", 0: bits };
		if (variant === 1) return { tag: "End", 0: BigInt.asIntN(64, bits) };
		if (variant === 2) return { tag: "Current", 0: BigInt.asIntN(64, bits) };
		throw new Error(`variant ${variant} names no case of a SeekFrom`);
	},
};

export const ioEmpty: Wire<Empty> = {
	encode() { return; },
	decode: () => new Empty(),
};

export const ioSink: Wire<Sink> = {
	encode() { return; },
	decode: () => new Sink(),
};

export const ioRepeat: Wire<Repeat> = {
	encode(writer, value) {
		writeU8(writer, value.byte);
	},
	decode: (reader) => new Repeat(readU8(reader)),
};

export function ioTake<T>(held: Wire<T>): Wire<Take<T>> {
	return {
		encode(writer, value) {
			held.encode(writer, value.inner);
			writeU64(writer, value.len);
			writeU64(writer, value.limit);
		},
		decode(reader) {
			const inner = held.decode(reader);
			const len = readU64(reader);
			return new Take(inner, len, readU64(reader));
		},
	};
}

export function ioChain<T, U>(first: Wire<T>, second: Wire<U>): Wire<Chain<T, U>> {
	return {
		encode(writer, value) {
			first.encode(writer, value.first);
			second.encode(writer, value.second);
			writeU8(writer, value.doneFirst ? 1 : 0);
		},
		decode(reader) {
			const head = first.decode(reader);
			const tail = second.decode(reader);
			return new Chain(head, tail, readU8(reader) === 1);
		},
	};
}

/**
 * An `io::Error`: which it is, then what it holds: the operating system's code, its kind, its kind
 * and message, or its kind and the error it was made of, which crosses as a trait object does.
 * `kinds` is the codec of its kind.
 */
export function ioError(kinds: Wire<ErrorKind>): Wire<IoError> {
	const custom = dynObject<Dyn<ErrorVtable>>();
	return of<IoError>({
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
				case "Custom":
					writeU8(writer, 3);
					kinds.encode(writer, repr.kind);
					custom.encode(writer, repr.error);
					return;
			}
		},
		decode(reader) {
			const tag = readU8(reader);
			if (tag === 0) return new IoError({ tag: "Os", code: readI32(reader) });
			if (tag === 1) return new IoError({ tag: "Kind", kind: kinds.decode(reader) });
			if (tag === 2) return new IoError({ tag: "SimpleMessage", kind: kinds.decode(reader), message: text.decode(reader) });
			if (tag === 3) return new IoError({ tag: "Custom", kind: kinds.decode(reader), error: custom.decode(reader) });
			return panic(`rydshift: a worker's message holds an \`io::Error\` of no form it has (${tag})`);
		},
	});
}

/** A file's `TryLockError`: the error of io it holds, or that the lock is held. */
export function fsTryLockError(errors: Wire<IoError>): Wire<TryLockError> {
	return of<TryLockError>({
		encode(writer, value) {
			if (value.tag === "WouldBlock") {
				writeU8(writer, 1);
				return;
			}
			writeU8(writer, 0);
			errors.encode(writer, value[0]);
		},
		decode(reader) {
			return readU8(reader) === 1 ? { tag: "WouldBlock" } : { tag: "Error", 0: errors.decode(reader) };
		},
	});
}
