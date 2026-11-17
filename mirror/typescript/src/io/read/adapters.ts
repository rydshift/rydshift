// The standard library's adapters of a reader: `Take` and `Chain` with their records, the
// iterators `bytes`, `lines` and `split` give, and `io::read_to_string`.
import { Iter } from "../../iter/iter.ts";
import { LITERAL, panic } from "../../lang/panic.ts";
import { ref, type Ref } from "../../lang/ref.ts";
import { stdLocations } from "../../lang/std-locations.ts";
import type { Option } from "../../option/index.ts";
import { some } from "../../option/option.ts";
import type { Result } from "../../result/index.ts";
import { err, ok } from "../../result/result.ts";
import { RustString } from "../../string/rust-string.ts";
import { length, set, type Slice, sliceMut, arrayOf } from "../../vec/indexing.ts";
import { type ByteCount, wrappingAdd } from "../count.ts";
import { IoError, kind } from "../error.ts";
import {
	type BufReadRecord, defaultReadExact, defaultReadLine, defaultReadToEnd, defaultReadToString, defaultReadUntil,
	defaultSkipUntil, type IoReadRecord, OK, type ReadCursor, type SeekRecord, type TextBuffer, type TextHolding,
} from "./defaults.ts";
import { defaultReadVectored } from "../vectored.ts";
import type { ReaderHint } from "./hints.ts";

/** How an adapter hands its record what it holds: the value itself, where a `&mut` of it is the
 * value, an object; the place of its field otherwise. */
export type Reach<H, R> = (get: () => H, set: (value: H) => void) => R;

export function heldReach<H>(get: () => H): H {
	return get();
}

export function placedReach<H>(get: () => H, set: (value: H) => void): Ref<H> {
	return ref(get, set);
}

/** `io::Take<T>`: a reader read up to `limit` more bytes of the `len` it was made with. */
export class Take<T> {
	constructor(public inner: T, public len: bigint, public limit: bigint) {}
}

/** `io::Chain<T, U>`: the first reader, then the second once the first has given everything. */
export class Chain<T, U> {
	constructor(public first: T, public second: U, public doneFirst: boolean) {}
}

/** `Take::limit`, `position` and `set_limit`, and what it holds. */
export function takeLimit<T>(take: Take<T>): bigint {
	return take.limit;
}

export function takePosition<T>(take: Take<T>): bigint {
	return take.len - take.limit;
}

export function takeSetLimit<T>(take: Take<T>, limit: bigint): undefined {
	take.len = limit;
	take.limit = limit;
	return undefined;
}

export function takeGetRef<T>(take: Take<T>): T {
	return take.inner;
}

/** `get_mut` of an adapter of what is no object: the place of what it holds. */
export function takeGetMutRef<T>(take: Take<T>): Ref<T> {
	return ref(() => take.inner, (value: T) => {
		take.inner = value;
	});
}

/** `Chain::get_ref` and `into_inner`: what it holds, as a pair; `get_mut`'s place of each, where
 * it is no object. */
export function chainGetRef<T, U>(chain: Chain<T, U>): [T, U] {
	return [chain.first, chain.second];
}

export function chainGetMut<T, U>(chain: Chain<T, U>, firstRef: boolean, secondRef: boolean): [T | Ref<T>, U | Ref<U>] {
	return [
		firstRef ? ref(() => chain.first, (value: T) => {
			chain.first = value;
		}) : chain.first,
		secondRef ? ref(() => chain.second, (value: U) => {
			chain.second = value;
		}) : chain.second,
	];
}

export function takeRead<T, R>(inner: IoReadRecord<R>, reach: Reach<T, R>): IoReadRecord<Take<T>> {
	const held = (take: Take<T>) => reach(() => take.inner, (value) => {
		take.inner = value;
	});
	const record: IoReadRecord<Take<T>> = {
		readBuf(take, buf, cursor) {
			if (take.limit === 0n) return ok(0);
			if (take.limit >= BigInt(length(buf))) {
				const read = inner.readBuf(held(take), buf, cursor);
				if (read.ok) take.limit -= BigInt(read.value);
				return read;
			}
			// Read into the bytes up to the limit; where that initializes them, the rest of the
			// cursor is zeroed too, so it is initialized whole.
			const limit = Number(take.limit);
			const wasInit = cursor.init;
			const limited: ReadCursor = { init: wasInit };
			const read = inner.readBuf(held(take), sliceMut(buf, 0, limit), limited);
			if (limited.init && !wasInit) {
				for (let index = limit; index < length(buf); index += 1) set(buf, index, 0);
				cursor.init = true;
			}
			if (read.ok) take.limit -= BigInt(read.value);
			return read;
		},
		read(take, buf) {
			if (take.limit === 0n) return ok(0);
			const max = take.limit < BigInt(length(buf)) ? Number(take.limit) : length(buf);
			const read = inner.read(held(take), sliceMut(buf, 0, max));
			if (read.ok) {
				if (BigInt(read.value) > take.limit) {
					panic("number of read bytes exceeds limit", LITERAL, "report", stdLocations().text.ioTakeLimit);
				}
				take.limit -= BigInt(read.value);
			}
			return read;
		},
		// Rust's default: the first buffer that holds a byte read into, up to the limit.
		readVectored: (take, buffers) => defaultReadVectored(record, take, buffers),
		isReadVectored: () => false,
		readExact: (take, buf) => defaultReadExact(record, take, buf),
		readToEnd: (take, buf) => defaultReadToEnd(record, take, buf),
		readToString: (take, buf) => defaultReadToString(record, take, buf),
	};
	return record;
}

/** `impl<T: BufRead> BufRead for Take<T>`: what the reader buffers, up to the limit. */
export function takeBufRead<T, R>(inner: BufReadRecord<R>, reach: Reach<T, R>): BufReadRecord<Take<T>> {
	const held = (take: Take<T>) => reach(() => take.inner, (value) => {
		take.inner = value;
	});
	const record: BufReadRecord<Take<T>> = {
		fillBuf(take) {
			if (take.limit === 0n) return ok([]);
			const buf = inner.fillBuf(held(take));
			if (!buf.ok) return buf;
			const cap = take.limit < BigInt(length(buf.value)) ? Number(take.limit) : length(buf.value);
			return ok(arrayOf(buf.value).slice(0, cap));
		},
		// An amount past the limit consumes only up to it, so a caller cannot reset the limit.
		consume(take, amount) {
			const consumed = BigInt(amount) < take.limit ? BigInt(amount) : take.limit;
			take.limit -= consumed;
			return inner.consume(held(take), Number(consumed));
		},
		readUntil: (take, byte, buf) => defaultReadUntil(record, take, byte, buf),
		skipUntil: (take, byte) => defaultSkipUntil(record, take, byte),
		readLine: (take, buf) => defaultReadLine(record, take, buf),
	};
	return record;
}

const U64_MAX = (1n << 64n) - 1n;
const I64_MAX = (1n << 63n) - 1n;
const I64_MIN = -(1n << 63n);

/** `position` moved by `offset`, where it stays within `u64`. */
function added(position: bigint, offset: bigint): bigint | undefined {
	const moved = position + offset;
	return moved < 0n || moved > U64_MAX ? undefined : moved;
}

/** `impl<T: Seek> Seek for Take<T>`: a place within the `len` it was made with, reached by relative
 * seeks of what it holds. */
export function takeSeek<T, R>(inner: SeekRecord<R>, reach: Reach<T, R>): SeekRecord<Take<T>> {
	const held = (take: Take<T>) => reach(() => take.inner, (value) => {
		take.inner = value;
	});
	const invalidInput = () => new IoError({ tag: "Kind", kind: "InvalidInput" });
	const position = (take: Take<T>) => take.len - take.limit;
	const moveBy = (take: Take<T>, offset: bigint): Result<undefined, IoError> => {
		const moved = inner.seekRelative(held(take), offset);
		if (moved.ok) take.limit = BigInt.asUintN(64, take.limit - BigInt.asUintN(64, offset));
		return moved;
	};
	const record: SeekRecord<Take<T>> = {
		seek(take, from) {
			const wanted = from.tag === "Start"
				? BigInt(from[0])
				: added(from.tag === "Current" ? position(take) : take.len, BigInt(from[0]));
			if (wanted === undefined || wanted > take.len) return err(invalidInput());
			while (wanted !== position(take)) {
				const difference = wanted - position(take);
				if (difference >= I64_MIN && difference <= I64_MAX) {
					const moved = moveBy(take, difference);
					if (!moved.ok) return moved;
					break;
				}
				const moved = moveBy(take, wanted > position(take) ? I64_MAX : I64_MIN);
				if (!moved.ok) return moved;
			}
			return ok(wanted);
		},
		rewind: (take) => {
			const moved = record.seek(take, { tag: "Start", 0: 0n });
			return moved.ok ? OK : moved;
		},
		streamPosition: (take) => ok(position(take)),
		seekRelative(take, offset) {
			const wanted = added(position(take), BigInt(offset));
			if (wanted === undefined || wanted > take.len) return err(invalidInput());
			return moveBy(take, BigInt(offset));
		},
	};
	return record;
}

/** `impl<T: BufRead, U: BufRead> BufRead for Chain<T, U>`: the first's buffer until it is empty,
 * then the second's. `read_line` is the default, as a character may be split between them. */
export function chainBufRead<T, U, R, S>(
	first: BufReadRecord<R>,
	second: BufReadRecord<S>,
	reachFirst: Reach<T, R>,
	reachSecond: Reach<U, S>,
): BufReadRecord<Chain<T, U>> {
	const { held, heldSecond } = chainReaches(reachFirst, reachSecond);
	const record: BufReadRecord<Chain<T, U>> = {
		fillBuf(chain) {
			if (!chain.doneFirst) {
				const buf = first.fillBuf(held(chain));
				if (!buf.ok) return buf;
				if (length(buf.value) === 0) chain.doneFirst = true;
				else return buf;
			}
			return second.fillBuf(heldSecond(chain));
		},
		consume: (chain, amount) =>
			chain.doneFirst ? second.consume(heldSecond(chain), amount) : first.consume(held(chain), amount),
		readUntil(chain, byte, buf) {
			let read: ByteCount = 0;
			if (!chain.doneFirst) {
				const firstRead = first.readUntil(held(chain), byte, buf);
				if (!firstRead.ok) return firstRead;
				read = wrappingAdd(read, firstRead.value);
				if (buf[buf.length - 1] === byte && firstRead.value !== 0) return ok(read);
				chain.doneFirst = true;
			}
			const secondRead = second.readUntil(heldSecond(chain), byte, buf);
			return secondRead.ok ? ok(wrappingAdd(read, secondRead.value)) : secondRead;
		},
		skipUntil: (chain, byte) => defaultSkipUntil(record, chain, byte),
		readLine: (chain, buf) => defaultReadLine(record, chain, buf),
	};
	return record;
}

/** How a chain hands each record what it holds. */
function chainReaches<T, U, R, S>(reachFirst: Reach<T, R>, reachSecond: Reach<U, S>) {
	return {
		held: (chain: Chain<T, U>) => reachFirst(() => chain.first, (value) => {
			chain.first = value;
		}),
		heldSecond: (chain: Chain<T, U>) => reachSecond(() => chain.second, (value) => {
			chain.second = value;
		}),
	};
}

export function chainRead<T, U, R, S>(
	first: IoReadRecord<R>,
	second: IoReadRecord<S>,
	reachFirst: Reach<T, R>,
	reachSecond: Reach<U, S>,
): IoReadRecord<Chain<T, U>> {
	const { held, heldSecond } = chainReaches(reachFirst, reachSecond);
	const record: IoReadRecord<Chain<T, U>> = {
		// The first reader's, until it writes nothing into a cursor with room, then the second's
		// into the same cursor, as initialized as the first left it.
		readBuf(chain, buf, cursor) {
			if (length(buf) === 0) return ok(0);
			if (!chain.doneFirst) {
				const read = first.readBuf(held(chain), buf, cursor);
				if (!read.ok || read.value !== 0) return read;
				chain.doneFirst = true;
			}
			return second.readBuf(heldSecond(chain), buf, cursor);
		},
		read(chain, buf) {
			if (!chain.doneFirst) {
				const read = first.read(held(chain), buf);
				if (!read.ok) return read;
				if (read.value === 0 && length(buf) !== 0) chain.doneFirst = true;
				else return read;
			}
			return second.read(heldSecond(chain), buf);
		},
		// The first reader's, until it reads nothing into buffers that hold a byte.
		readVectored(chain, buffers) {
			if (!chain.doneFirst) {
				const read = first.readVectored(held(chain), buffers);
				if (!read.ok) return read;
				if (read.value === 0 && arrayOf(buffers).some((buffer) => length(buffer) > 0)) chain.doneFirst = true;
				else return read;
			}
			return second.readVectored(heldSecond(chain), buffers);
		},
		isReadVectored: (chain) => first.isReadVectored(held(chain)) || second.isReadVectored(heldSecond(chain)),
		readExact: (chain, buf) => defaultReadExact(record, chain, buf),
		readToEnd(chain, buf) {
			let read: ByteCount = 0;
			if (!chain.doneFirst) {
				const firstRead = first.readToEnd(held(chain), buf);
				if (!firstRead.ok) return firstRead;
				read = wrappingAdd(read, firstRead.value);
				chain.doneFirst = true;
			}
			const secondRead = second.readToEnd(heldSecond(chain), buf);
			return secondRead.ok ? ok(wrappingAdd(read, secondRead.value)) : secondRead;
		},
		readToString: (chain, buf) => defaultReadToString(record, chain, buf),
	};
	return record;
}

/** `io::Bytes<R>`: a byte at a time, `Interrupted` tried again. */
export class Bytes<H, R> extends Iter<Result<number, IoError>> {
	constructor(
		public reader: H,
		readonly record: IoReadRecord<R>,
		readonly reach: Reach<H, R>,
		readonly hint?: ReaderHint<H>,
		readonly dropReader?: (reader: H) => void,
	) {
		super();
	}

	/** The value of the program's it reads through, while generic code holds the function made of it in its place. */
	kept: { readonly value: H } | undefined = undefined;

	held(): R {
		return this.reach(() => (this.kept === undefined ? this.reader : this.kept.value), (value) => {
			if (this.kept === undefined) this.reader = value;
			else this.kept = { value };
		});
	}

	/** The reader's `SizeHint`, where its type has one. */
	override sizeHint(): [number, Option<number>] {
		return this.hint === undefined ? [0, null] : this.hint(this.reader);
	}

	/** Drops the reader it holds, as its Rust type's field drops it. */
	override drop(): undefined {
		this.dropReader?.(this.reader);
		return undefined;
	}

	next(): Option<Result<number, IoError>> {
		const byte = [0];
		for (;;) {
			const read = this.record.read(this.held(), byte);
			if (!read.ok) {
				if (kind(read.error) === "Interrupted") continue;
				return some(read);
			}
			return read.value === 0 ? null : some(ok(byte[0] ?? 0));
		}
	}
}

/** `io::Lines<B>`: each line, without its `\n` or `\r\n`, a new string each. */
export class Lines<H, B, T extends string | RustString> extends Iter<Result<T, IoError>> {
	constructor(
		public reader: H,
		readonly record: BufReadRecord<B>,
		readonly reach: Reach<H, B>,
		readonly text: TextHolding<T>,
		readonly dropReader?: (reader: H) => void,
	) {
		super();
	}

	/** The value of the program's it reads through, while generic code holds the function made of it in its place. */
	kept: { readonly value: H } | undefined = undefined;

	held(): B {
		return this.reach(() => (this.kept === undefined ? this.reader : this.kept.value), (value) => {
			if (this.kept === undefined) this.reader = value;
			else this.kept = { value };
		});
	}

	override drop(): undefined {
		this.dropReader?.(this.reader);
		return undefined;
	}

	next(): Option<Result<T, IoError>> {
		const place: TextBuffer = { v: this.text.empty() };
		const read = this.record.readLine(this.held(), place);
		if (!read.ok) return some(read);
		if (read.value === 0) return null;
		const line = place.v;
		const text = line instanceof RustString ? line.text : line;
		let kept = text;
		if (kept.endsWith("\n")) {
			kept = kept.slice(0, -1);
			if (kept.endsWith("\r")) kept = kept.slice(0, -1);
		}
		if (!(line instanceof RustString)) return some(ok(this.text.held(kept)));
		const cut = line.len - (text.length - kept.length);
		return some(ok(this.text.held(new RustString(kept, cut, line.cap))));
	}
}

/** `io::Split<B>`: each run of bytes before `delimiter`. */
export class Split<H, B> extends Iter<Result<number[], IoError>> {
	constructor(
		public reader: H,
		readonly record: BufReadRecord<B>,
		readonly reach: Reach<H, B>,
		readonly delimiter: number,
		readonly dropReader?: (reader: H) => void,
	) {
		super();
	}

	/** The value of the program's it reads through, while generic code holds the function made of it in its place. */
	kept: { readonly value: H } | undefined = undefined;

	held(): B {
		return this.reach(() => (this.kept === undefined ? this.reader : this.kept.value), (value) => {
			if (this.kept === undefined) this.reader = value;
			else this.kept = { value };
		});
	}

	override drop(): undefined {
		this.dropReader?.(this.reader);
		return undefined;
	}

	next(): Option<Result<number[], IoError>> {
		const run: number[] = [];
		const read = this.record.readUntil(this.held(), this.delimiter, run);
		if (!read.ok) return some(read);
		if (read.value === 0) return null;
		if (run[run.length - 1] === this.delimiter) run.pop();
		return some(ok(run));
	}
}

/** `io::read_to_string`: every byte the reader gives, as text where it is UTF-8. */
export function readToString<H, R, T extends string | RustString>(
	reader: H,
	record: IoReadRecord<R>,
	reach: Reach<H, R>,
	text: TextHolding<T>,
): Result<T, IoError> {
	let held = reader;
	const place: TextBuffer = { v: text.empty() };
	const read = record.readToString(reach(() => held, (value) => {
		held = value;
	}), place);
	return read.ok ? ok(text.held(place.v)) : read;
}

/** `Read::bytes`, `Read::take` and `Read::chain`, and `BufRead::lines` and `BufRead::split`. */
export function bytes<H, R>(
	reader: H,
	record: IoReadRecord<R>,
	reach: Reach<H, R>,
	hint?: ReaderHint<H>,
	dropReader?: (reader: H) => void,
): Bytes<H, R> {
	return new Bytes(reader, record, reach, hint, dropReader);
}

export function take<T>(reader: T, limit: bigint | number): Take<T> {
	return new Take(reader, BigInt(limit), BigInt(limit));
}

export function chain<T, U>(first: T, second: U): Chain<T, U> {
	return new Chain(first, second, false);
}

export function lines<H, B, T extends string | RustString>(
	reader: H,
	record: BufReadRecord<B>,
	reach: Reach<H, B>,
	text: TextHolding<T>,
	dropReader?: (reader: H) => void,
): Lines<H, B, T> {
	return new Lines(reader, record, reach, text, dropReader);
}

export function split<H, B>(
	reader: H,
	record: BufReadRecord<B>,
	reach: Reach<H, B>,
	delimiter: number,
	dropReader?: (reader: H) => void,
): Split<H, B> {
	return new Split(reader, record, reach, delimiter, dropReader);
}
