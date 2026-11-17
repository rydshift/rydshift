// The io adapters that read or write through a value of the program's they hold, turned in place
// where generic code takes that value as a function: what they read or write through still
// reaches the value, which they keep while the function stands in its place.

import type { BufWriter, IntoInnerError } from "./buffered/writer.ts";
import type { LineWriter } from "./buffered/line-writer.ts";

/** What holds a value of the program's it reads or writes through, and keeps it while turned. */
interface Keeping<T> {
	kept: { readonly value: T } | undefined;
}

/**
 * What `mapping` makes of `value`, `holder`'s: where it is the function generic code takes, the
 * value is kept for what reads or writes through it, and where it is the value again, let go.
 */
function turnedKept<T>(holder: Keeping<T>, value: T, mapping: (value: T) => unknown): unknown {
	const turned = mapping(value);
	if (typeof turned !== "function") holder.kept = undefined;
	else if (holder.kept === undefined) holder.kept = { value };
	return turned;
}

/** Turns the writer a `BufWriter` holds, in place. */
export function mapWriter<W>(writer: BufWriter<W>, mapping: (value: W) => unknown): undefined {
	Reflect.set(writer, "inner", turnedKept(writer, writer.inner, mapping));
}

/** Turns the writer a `LineWriter`'s buffer holds, in place. */
export function mapLineWriter<W>(writer: LineWriter<W>, mapping: (value: W) => unknown): undefined {
	mapWriter(writer.inner, mapping);
}

/** Turns the reader an io `Bytes`, `Lines` or `Split` holds, in place. */
export function mapReader<H>(adapter: Keeping<H> & { reader: H }, mapping: (value: H) => unknown): undefined {
	Reflect.set(adapter, "reader", turnedKept(adapter, adapter.reader, mapping));
}

/** Turns the writer an `IntoInnerError` gives back, in place. */
export function mapIntoInnerWriter<W>(error: IntoInnerError<W>, mapping: (value: W) => unknown): undefined {
	Reflect.set(error, "writer", mapping(error.writer));
}
