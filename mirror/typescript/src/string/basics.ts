import type { Location } from "../lang/location.ts";
import type { Iter } from "../iter/iter.ts";
import type { Option } from "../option/option.ts";
import type { RangeBounds } from "../ops/range.ts";
import {
	drain as drainPrimitive,
	drainIterRange as drainIterRangePrimitive,
	drainRange as drainRangePrimitive,
	insert as insertPrimitive,
	insertStr as insertStrPrimitive,
	pop as popPrimitive,
	remove as removePrimitive,
	replaceRange as replaceRangePrimitive,
	retain as retainPrimitive,
	splitOff as splitOffPrimitive,
	truncate as truncatePrimitive,
} from "../str/mutation.ts";
import { assignInPlace, deref, isRef, PlacedRef, ref, type Ref } from "../lang/ref.ts";
import { bufferPlace } from "./buffer.ts";
import { textLength } from "../str/utf8.ts";
import type { Count } from "../vec/capacity.ts";
import type { Integer } from "../num/integer/spec.ts";
import { exactReservedCapacity, reservedCapacity, withCapacityValue } from "./capacity.ts";
import { RustString } from "./rust-string.ts";
import { sliceRangeMut as sliceStrRangeMut } from "../str/range-mut.ts";

export function newString(): RustString { return new RustString("", 0, 0); }
export function withCapacity(capacityValue: Count): RustString { return new RustString("", 0, withCapacityValue(capacityValue)); }
export function from(text: string): RustString { const length = textLength(text); return new RustString(text, length, length); }
export function fromChar(character: string): RustString { return from(character); }
/** `<str>::into_string`: the box's buffer, which holds exactly its text. */
export function intoString(boxed: string): RustString { return from(boxed); }
export function len(value: RustString): number { return value.len; }
export function isEmpty(value: RustString): boolean { return value.len === 0; }
export function capacity(value: RustString): number { return value.cap; }
export function asStr(value: RustString): string { return value.text; }
export function sliceRangeMut(value: Ref<RustString>, range: RangeBounds<number>, at?: Location): Ref<string> {
	return sliceStrRangeMut(lentStr(value), range, at);
}
/** `sliceRangeMut` where the program reads the address of text: the range where it lies in the buffer. */
export function placedSliceRangeMut(value: Ref<RustString>, range: RangeBounds<number>, at?: Location): Ref<string> {
	return sliceStrRangeMut(placedLentStr(value), range, at);
}
export function reserve(value: RustString, additional: Count): RustString { return new RustString(value.text, value.len, reservedCapacity(value, additional), value.buffer); }
export function reserveExact(value: RustString, additional: Count): RustString { return new RustString(value.text, value.len, exactReservedCapacity(value, additional), value.buffer); }
export function shrinkToFit(value: RustString): RustString { return new RustString(value.text, value.len, value.len, value.buffer); }
export function shrinkTo(value: RustString, minimum: Count): RustString {
	const exactMinimum = typeof minimum === "bigint" ? minimum : BigInt(minimum);
	if (exactMinimum >= BigInt(value.cap)) return value;
	const checked = Number(exactMinimum);
	return new RustString(value.text, value.len, Math.min(value.cap, Math.max(value.len, checked)), value.buffer);
}

function appended(value: RustString, suffix: string): RustString {
	const suffixLength = textLength(suffix);
	return new RustString(value.text + suffix, value.len + suffixLength, reservedCapacity(value, suffixLength), value.buffer);
}

export function push(value: RustString, character: string): RustString { return appended(value, character); }
export function pushStr(value: RustString, text: string): RustString { return appended(value, text); }
export function add(value: RustString, text: string): RustString { return appended(value, text); }
export function insert(value: RustString, byteIndex: Integer, character: string, at?: Location): RustString {
	const text = insertPrimitive(value.text, byteIndex, character, at);
	return new RustString(text, value.len + textLength(character), reservedCapacity(value, textLength(character)), value.buffer);
}
export function insertStr(value: RustString, byteIndex: Integer, inserted: string, at?: Location): RustString {
	const text = insertStrPrimitive(value.text, byteIndex, inserted, at);
	return new RustString(text, value.len + textLength(inserted), reservedCapacity(value, textLength(inserted)), value.buffer);
}
/** `String::replace_range`, which reserves room for what the replacement adds before splicing it. */
export function replaceRange(value: RustString, range: RangeBounds<Integer>, replaceWith: string, at?: Location): RustString {
	const text = replaceRangePrimitive(value.text, range, replaceWith, at);
	const length = textLength(text);
	return new RustString(text, length, length > value.len ? reservedCapacity(value, length - value.len) : value.cap, value.buffer);
}
export function remove(value: RustString, byteIndex: Integer, at?: Location): [RustString, string] {
	const [text, character] = removePrimitive(value.text, byteIndex, at);
	return [new RustString(text, value.len - textLength(character), value.cap, value.buffer), character];
}
export function pop(value: RustString): [RustString, Option<string>] {
	const [text, character] = popPrimitive(value.text);
	return [new RustString(text, textLength(text), value.cap, value.buffer), character];
}
export function truncate(value: RustString, byteLength: Integer, at?: Location): RustString {
	const text = truncatePrimitive(value.text, byteLength, at);
	return new RustString(text, textLength(text), value.cap, value.buffer);
}
export function clear(value: RustString): RustString { return new RustString("", 0, value.cap, value.buffer); }
export function retain(value: RustString, predicate: (character: string) => boolean): RustString {
	const text = retainPrimitive(value.text, predicate);
	return new RustString(text, textLength(text), value.cap, value.buffer);
}
export function splitOff(value: RustString, byteIndex: Integer, at?: Location): [RustString, RustString] {
	const [head, tail] = splitOffPrimitive(value.text, byteIndex, at);
	const split = from(tail);
	// At its start the tail takes the buffer, and the string keeps one of the same capacity.
	return byteIndex === 0
		? [new RustString(head, textLength(head), value.cap), new RustString(tail, split.len, value.cap, value.buffer)]
		: [new RustString(head, textLength(head), value.cap, value.buffer), split];
}
export function drain(value: RustString, start: number, end: number): [RustString, string] {
	const [text, drained] = drainPrimitive(value.text, start, end);
	return [new RustString(text, textLength(text), value.cap, value.buffer), drained];
}
export function drainRange(value: RustString, range: RangeBounds<Integer>, at?: Location): [RustString, string] {
	const [text, drained] = drainRangePrimitive(value.text, range, at);
	return [new RustString(text, textLength(text), value.cap, value.buffer), drained];
}

/** `String::drain` as generated code takes it: the string afterwards, which keeps its buffer, and the drained chars. */
export function drainIterRange(value: RustString, range: RangeBounds<Integer>, at?: Location): [RustString, Iter<string>] {
	const [text, drained] = drainIterRangePrimitive(value.text, range, at);
	return [new RustString(text, textLength(text), value.cap, value.buffer), drained];
}

/** `lentStr` where the program reads the address of text: the text where the buffer lies. */
export function placedLentStr(target: RustString | Ref<RustString>): Ref<string> {
	return new PlacedRef(lentStr(target), bufferPlace(deref(target)));
}

export function lentStr(target: RustString | Ref<RustString>): Ref<string> {
	return ref(
		() => deref(target).text,
		(text) => {
			const current = deref(target);
			const replacement = new RustString(text, textLength(text), current.cap, current.buffer);
			if (isRef(target)) target.v = replacement;
			else assignInPlace(target, replacement);
		},
	);
}
