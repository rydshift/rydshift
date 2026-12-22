// The iterators a reader's `bytes`, `lines` and `split` give, and `io::read_to_string`.
import { Iter } from "../../iter/iter.ts";
import type { Option } from "../../option/option.ts";
import { some } from "../../option/option.ts";
import type { Result } from "../../result/result.ts";
import { ok } from "../../result/result.ts";
import { RustString } from "../../string/rust-string.ts";
import { length } from "../../vec/indexing.ts";
import { IoError, kind } from "../error.ts";
import { type BufReadRecord, type IoReadRecord, type TextBuffer, type TextHolding } from "./defaults.ts";
import type { ReaderHint } from "./hints.ts";
import type { Reach } from "./adapters.ts";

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
		return some(ok(this.text.held(new RustString(kept, cut, line.cap, line.buffer))));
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
