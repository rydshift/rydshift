// What of `RawVec` the runtime keeps of a vector, a deque's buffer and a heap's: the layout of its
// elements, where the code that made it handed it, and its cap, as Rust's growth gives it. A
// vector is the array it holds, so what it grows by is kept beside it, by the array. One made
// where nothing handed the layout keeps none, and its capacity cannot be read.
import { LITERAL, panic } from "../lang/panic.ts";
import { stdAt } from "../lang/std-site.ts";
import { CAPACITY_OVERFLOW } from "../lang/std-locations.ts";
import { exactSize, type RustLayout } from "../slice/sort/rust-layout.ts";

const USIZE_MAX_EXACT = (1n << 64n) - 1n;
const ISIZE_MAX = (1n << 63n) - 1n;

/** A count, as the program holds a `usize`: exact as a bigint, and `usize::MAX` the number nearest it. */
export type Count = number | bigint;

/** `count` exactly, `usize::MAX` where it is the number that stands for it. */
export function exactCount(count: Count): bigint {
	const exact = typeof count === "bigint" ? count : BigInt(count);
	return exact > USIZE_MAX_EXACT ? USIZE_MAX_EXACT : exact;
}

/** What a buffer grows by, and its cap. */
export interface Buffer {
	readonly layout: RustLayout;
	cap: number;
}

const buffers = new WeakMap<object, Buffer>();

function zeroSized(layout: RustLayout): boolean {
	return layout.size === 0;
}

/** `RawVec::MIN_NON_ZERO_CAP`. */
export function minimumNonZeroCap<L extends RustLayout>(layout: L): number {
	return layout.size === 1 ? 8 : layout.size <= 1024 ? 4 : 1;
}

/** Whether `count` elements of `layout` are over `isize::MAX` bytes, as `Layout::array` refuses. */
function overflows(count: Count, layout: RustLayout): boolean {
	return exactCount(count) * exactSize(layout.size) > ISIZE_MAX - BigInt(layout.align - 1);
}

export function capacityOverflow(): never {
	return panic("capacity overflow", LITERAL, "report", stdAt(CAPACITY_OVERFLOW));
}

/** `RawVec::grow_amortized(len, additional)`: the cap it grows to, or `undefined` where that overflows. */
function amortizedChecked(buffer: Buffer, length: number, additional: Count): number | undefined {
	const required = BigInt(length) + exactCount(additional);
	if (zeroSized(buffer.layout) || required > USIZE_MAX_EXACT) return undefined;
	const doubled = BigInt(buffer.cap) * 2n;
	const minimum = BigInt(minimumNonZeroCap(buffer.layout));
	const grown = doubled > required ? (doubled > minimum ? doubled : minimum) : required > minimum ? required : minimum;
	return overflows(grown, buffer.layout) ? undefined : Number(grown);
}

/** `RawVec::grow_exact(len, additional)`: the cap it grows to, or `undefined` where that overflows. */
function exactChecked(buffer: Buffer, length: number, additional: Count): number | undefined {
	const required = BigInt(length) + exactCount(additional);
	if (zeroSized(buffer.layout) || required > USIZE_MAX_EXACT) return undefined;
	return overflows(required, buffer.layout) ? undefined : Number(required);
}

function amortized(buffer: Buffer, length: number, additional: Count): number {
	return amortizedChecked(buffer, length, additional) ?? capacityOverflow();
}

function exact(buffer: Buffer, length: number, additional: Count): number {
	return exactChecked(buffer, length, additional) ?? capacityOverflow();
}

/** `RawVec<u8>`'s amortized capacity, for an immutable owner of a byte buffer. */
export function amortizedByteCapacity(capacityValue: number, length: number, additional: Count): number {
	return amortized({ layout: { size: 1, align: 1 }, cap: capacityValue }, length, additional);
}

/** `RawVec<u8>`'s exact capacity, for an immutable owner of a byte buffer. */
export function exactByteCapacity(length: number, additional: Count): number {
	return exact({ layout: { size: 1, align: 1 }, cap: length }, length, additional);
}

/** Checks that an exact byte capacity can be allocated. */
export function checkedByteCapacity(capacityValue: Count): number {
	return exactByteCapacity(0, capacityValue);
}

/** Whether `additional` more elements need more room than `buffer` has for `length`. */
function needsToGrow(buffer: Buffer, length: number, additional: Count): boolean {
	const room = zeroSized(buffer.layout) ? USIZE_MAX_EXACT : BigInt(buffer.cap);
	return exactCount(additional) > room - BigInt(length);
}

/**
 * `values`, made by code that handed its elements' layout, with room for `cap` elements: refused
 * as Rust's is where they cannot be laid out. Nothing is kept where the layout was not handed.
 */
export function made<T, L extends RustLayout>(values: T[], layout: L | undefined, cap: Count = values.length): T[] {
	if (layout === undefined) return values;
	if (!zeroSized(layout) && overflows(cap, layout)) capacityOverflow();
	buffers.set(values, { layout, cap: Number(exactCount(cap)) });
	return values;
}

/** What `values` grows by, given to `into` as well: a buffer that moves to another array. */
export function moved<T>(values: readonly T[], into: T[]): T[] {
	const buffer = buffers.get(values);
	if (buffer !== undefined) buffers.set(into, { layout: buffer.layout, cap: buffer.cap });
	return into;
}

/** The layout `values` grows by, where it was handed. */
export function layoutOf<T>(values: readonly T[]): RustLayout | undefined {
	return buffers.get(values)?.layout;
}

/**
 * `capacity`: `usize::MAX` for zero-sized elements, as the runtime gives a `usize`: a number, `2 ** 64` standing for
 * the maximum, which a program that holds it otherwise converts.
 */
export function capacity<T>(values: readonly T[]): number {
	const buffer = buffers.get(values);
	if (buffer === undefined) {
		throw new Error("rydshift: the capacity of a vector made where nothing handed its elements' layout");
	}
	return zeroSized(buffer.layout) ? 2 ** 64 : buffer.cap;
}

/** `reserve`: room for `additional` more past what `values` holds, grown as `RawVec` grows. */
export function reserved<T>(values: readonly T[], additional: Count): undefined {
	const buffer = buffers.get(values);
	if (buffer !== undefined && needsToGrow(buffer, values.length, additional)) {
		buffer.cap = amortized(buffer, values.length, additional);
	}
	return undefined;
}

/** `reserve_exact`. */
export function reservedExactly<T>(values: readonly T[], additional: Count): undefined {
	const buffer = buffers.get(values);
	if (buffer !== undefined && needsToGrow(buffer, values.length, additional)) {
		buffer.cap = exact(buffer, values.length, additional);
	}
	return undefined;
}

/**
 * `try_reserve` and `try_reserve_exact` of `values`, grown as `RawVec` grows them: whether the
 * room asked for fits, which leaves the cap as it was where it does not.
 */
export function triedReserved<T>(values: readonly T[], additional: Count, exactly: boolean): boolean {
	const buffer = buffers.get(values);
	return buffer === undefined || triedBuffer(buffer, values.length, additional, exactly);
}

/** `try_reserve` and `try_reserve_exact` of a buffer that holds `length` elements apart from any array. */
export function triedBuffer(buffer: Buffer, length: number, additional: Count, exactly: boolean): boolean {
	if (!needsToGrow(buffer, length, additional)) return true;
	const grown = exactly ? exactChecked(buffer, length, additional) : amortizedChecked(buffer, length, additional);
	if (grown === undefined) return false;
	buffer.cap = grown;
	return true;
}

/** `RawVec::grow_one`, before `push` or `insert` adds to `values`. */
export function grownByOne<T>(values: readonly T[]): undefined {
	const buffer = buffers.get(values);
	if (buffer !== undefined && !zeroSized(buffer.layout) && values.length === buffer.cap) {
		buffer.cap = amortized(buffer, values.length, 1);
	}
	return undefined;
}

/** `shrink_to(minimum)`, and `shrink_to_fit` as `shrink_to(0)`. */
export function shrunk<T>(values: readonly T[], minimum: number): undefined {
	const buffer = buffers.get(values);
	if (buffer !== undefined && !zeroSized(buffer.layout) && buffer.cap > minimum) {
		buffer.cap = Math.max(values.length, minimum);
	}
	return undefined;
}

/** A buffer of `layout` with room for `cap` elements, refused as Rust's is where they cannot be laid out. */
export function madeBuffer<L extends RustLayout>(layout: L, cap: Count): Buffer {
	if (!zeroSized(layout) && overflows(cap, layout)) capacityOverflow();
	return { layout, cap: Number(exactCount(cap)) };
}

/** Whether `buffer`'s elements take no room. */
export function zeroSizedBuffer(buffer: Buffer): boolean {
	return zeroSized(buffer.layout);
}

/** `reserve` of a buffer that holds `length` elements apart from any array: a deque's ring. */
export function reserveBuffer(buffer: Buffer, length: number, additional: Count): undefined {
	if (needsToGrow(buffer, length, additional)) buffer.cap = amortized(buffer, length, additional);
	return undefined;
}

/** `reserve_exact` of such a buffer. */
export function reserveBufferExactly(buffer: Buffer, length: number, additional: Count): undefined {
	if (needsToGrow(buffer, length, additional)) buffer.cap = exact(buffer, length, additional);
	return undefined;
}

/** `RawVec::grow_one` of such a buffer, full at `length`. */
export function growBufferByOne(buffer: Buffer, length: number): undefined {
	if (zeroSized(buffer.layout) || length === buffer.cap) buffer.cap = amortized(buffer, length, 1);
	return undefined;
}

/** `shrink_to(minimum)` of such a buffer. */
export function shrinkBuffer(buffer: Buffer, length: number, minimum: number): undefined {
	if (!zeroSized(buffer.layout) && buffer.cap > minimum) buffer.cap = Math.max(length, minimum);
	return undefined;
}

/** Whether `values` is as long as its cap, so the next element needs it to grow. */
export function full<T>(values: readonly T[]): boolean {
	const buffer = buffers.get(values);
	return buffer !== undefined && !zeroSized(buffer.layout) && values.length >= buffer.cap;
}

/** The buffer `values` holds, where its layout was handed: what a vector's `IntoIter` keeps. */
/** `target` written back as `source`, what an island made of it: its elements and its buffer. */
export function adopt<T>(target: T[], source: readonly T[]): undefined {
	target.length = source.length;
	source.forEach((value, index) => { target[index] = value; });
	const buffer = buffers.get(source);
	if (buffer === undefined) buffers.delete(target);
	else buffers.set(target, buffer);
}

export function bufferOf<T>(values: readonly T[]): Buffer | undefined {
	const buffer = buffers.get(values);
	return buffer === undefined ? undefined : { layout: buffer.layout, cap: buffer.cap };
}

/**
 * The cap of a vector of `into` collected in `buffer`, where Rust collects it in place: neither
 * layout zero-sized, the alignments the same, and an element at most as large as the buffer's.
 */
export function inPlaceCap<L extends RustLayout>(buffer: Buffer, into: L): number | undefined {
	const from = buffer.layout;
	if (zeroSized(from) || zeroSized(into) || from.align !== into.align || from.size < into.size) return undefined;
	return Number((BigInt(buffer.cap) * exactSize(from.size)) / exactSize(into.size));
}
