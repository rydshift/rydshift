// A count of bytes a reader or a writer gives: a number while it is safe, and a bigint past 2^53,
// which only an impl of the program's can give, since every length is below it. Rust hands such a
// count back exactly and prints it exactly in its panics, so the runtime keeps it as it was given.

export type ByteCount = number | bigint;

/** `count`, a `usize` a program holds as a bigint, as the runtime counts. */
export function exactCount(count: bigint): ByteCount {
	return count <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(count) : count;
}

/** `count` where it reaches no further than `length`; `past` is handed it otherwise, and panics as
 * Rust does there, a count past 2^53 among them. */
export function withinLength(count: ByteCount, length: number, past: (count: ByteCount) => never): number {
	if (typeof count === "bigint" || count > length) return past(count);
	return count;
}

/** `count`, of bytes the runtime holds or of a cursor that keeps it within its buffer: a number,
 * as every length is. */
export function madeCount(count: ByteCount): number {
	if (typeof count === "bigint") throw new Error("rydshift: a count of bytes held past 2^53");
	return count;
}

/** `left + right` as the standard library adds two `usize`s, which it is built to wrap. */
export function wrappingAdd(left: ByteCount, right: ByteCount): ByteCount {
	if (typeof left === "number" && typeof right === "number" && Number.isSafeInteger(left + right)) return left + right;
	return exactCount(BigInt.asUintN(64, BigInt(left) + BigInt(right)));
}
