// The codecs of the library's readers and writers a worker's message carries: a cursor, as what
// it holds and its place; a `SeekFrom`; `io::empty`, `io::repeat` and `io::sink`; and `Take` and
// `Chain`, as what they read and where they are in it.
import { Chain, Take } from "../io/read/adapters.ts";
import type { SeekFrom } from "../io/read/defaults.ts";
import { Cursor, Empty, Repeat, Sink } from "../io/read/readers.ts";
import { readU64, readU8, readVariant, type Wire, writeU64, writeU8, writeVariant } from "./wire.ts";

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
	encode() {},
	decode: () => new Empty(),
};

export const ioSink: Wire<Sink> = {
	encode() {},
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
