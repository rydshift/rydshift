// The codecs of a reader's iterators in a worker's message (`bytes`, `lines`, `split`): the reader
// they hold, by its codec, made again reading through its record as the call that made them read.
import type { Reach } from "../../io/read/adapters.ts";
import { Bytes, Lines, Split } from "../../io/read/iterators.ts";
import type { BufReadRecord, IoReadRecord, TextHolding } from "../../io/read/defaults.ts";
import type { ReaderHint } from "../../io/read/hints.ts";
import type { IoError } from "../../io/error.ts";
import { panic } from "../../lang/panic.ts";
import type { Result } from "../../result/result.ts";
import type { RustString } from "../../string/rust-string.ts";
import { readU8, type Wire, writeU8 } from "../wire.ts";
import type { Adapted } from "./items.ts";

function unheld(kind: string): never {
	return panic(`rydshift: a worker's message holds as ${kind} an iterator of another kind`);
}

/** `io::Bytes<R>`: the reader. */
export function readerBytes<H, R>(
	reader: Wire<H>,
	record: IoReadRecord<R>,
	reach: Reach<H, R>,
	hint: ReaderHint<H> | undefined,
	dropReader: ((reader: H) => void) | undefined,
): Adapted<Result<number, IoError>> {
	return {
		holds: (value) => value instanceof Bytes,
		write(writer, value) {
			if (!(value instanceof Bytes)) return unheld("a reader's bytes");
			reader.encode(writer, value.reader);
		},
		read: (bytes) => new Bytes(reader.decode(bytes), record, reach, hint, dropReader),
		clone: () => undefined,
	};
}

/** `io::Lines<B>`: the reader. */
export function readerLines<H, B, T extends string | RustString>(
	reader: Wire<H>,
	record: BufReadRecord<B>,
	reach: Reach<H, B>,
	text: TextHolding<T>,
	dropReader: ((reader: H) => void) | undefined,
): Adapted<Result<T, IoError>> {
	return {
		holds: (value) => value instanceof Lines,
		write(writer, value) {
			if (!(value instanceof Lines)) return unheld("a reader's lines");
			reader.encode(writer, value.reader);
		},
		read: (bytes) => new Lines(reader.decode(bytes), record, reach, text, dropReader),
		clone: () => undefined,
	};
}

/** `io::Split<B>`: the byte it splits at, then the reader. */
export function readerSplit<H, B>(
	reader: Wire<H>,
	record: BufReadRecord<B>,
	reach: Reach<H, B>,
	dropReader: ((reader: H) => void) | undefined,
): Adapted<Result<number[], IoError>> {
	return {
		holds: (value) => value instanceof Split,
		write(writer, value) {
			if (!(value instanceof Split)) return unheld("a reader's split");
			writeU8(writer, value.delimiter);
			reader.encode(writer, value.reader);
		},
		read(bytes) {
			const delimiter = readU8(bytes);
			return new Split(reader.decode(bytes), record, reach, delimiter, dropReader);
		},
		clone: () => undefined,
	};
}
