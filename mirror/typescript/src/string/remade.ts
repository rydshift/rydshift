import type { StrPattern } from "../str/str.ts";
import {
	repeat as repeatPrimitive,
	replace as replacePrimitive,
	replacen as replacenPrimitive,
	toAsciiLowercase as asciiLowerPrimitive,
	toAsciiUppercase as asciiUpperPrimitive,
	toLowercase as lowerPrimitive,
	toUppercase as upperPrimitive,
} from "../str/operations.ts";
import { textLength } from "../str/utf8.ts";
import type { Count } from "../vec/capacity.ts";
import { checkedByteCapacity, exactCount } from "../vec/capacity.ts";
import { newString, push, pushStr } from "./basics.ts";
import { RustString } from "./rust-string.ts";
import type { Slice } from "../vec/indexing.ts";

function replacementCapacity(value: string, pattern: StrPattern, replacement: string, count: Count | null): RustString {
	const output = count === null ? replacePrimitive(value, pattern, replacement) : replacenPrimitive(value, pattern, replacement, count);
	if (count === null && typeof pattern === "string" && textLength(pattern) === 1 && textLength(replacement) === 1) {
		return new RustString(output, textLength(output), textLength(output));
	}
	const patternLength = typeof pattern === "string" ? textLength(pattern) : null;
	let made = new RustString("", 0, count === null && patternLength !== null && patternLength <= textLength(replacement) ? textLength(value) : count === null ? 0 : 32);
	let start = 0;
	let replacements = 0;
	const limited = count ?? Number.POSITIVE_INFINITY;
	if (typeof pattern === "string") {
		if (pattern === "") {
			if (replacements < limited) {
				made = pushStr(made, replacement);
				replacements += 1;
			}
			for (const character of value) {
				if (replacements >= limited) break;
				made = pushStr(made, character);
				made = pushStr(made, replacement);
				start += character.length;
				replacements += 1;
			}
		} else {
			while (replacements < limited) {
				const found = value.indexOf(pattern, start);
				if (found < 0) break;
				made = pushStr(made, value.slice(start, found));
				made = pushStr(made, replacement);
				start = found + pattern.length;
				replacements += 1;
			}
		}
	} else {
		for (let index = 0; index < value.length && replacements < limited;) {
			const character = [...value.slice(index)][0] ?? "";
			const matched = typeof pattern === "function" ? pattern(character) : pattern.includes(character);
			if (matched) {
				made = pushStr(made, value.slice(start, index));
				made = pushStr(made, replacement);
				start = index + character.length;
				replacements += 1;
			}
			index += character.length;
		}
	}
	made = pushStr(made, value.slice(start));
	if (made.text !== output) throw new Error("rydshift: replacement search did not match the primitive string runtime");
	return made;
}

export function replace(value: string, pattern: StrPattern, replacement: string): RustString { return replacementCapacity(value, pattern, replacement, null); }
export function replacen(value: string, pattern: StrPattern, replacement: string, count: Count): RustString { return replacementCapacity(value, pattern, replacement, count); }
export const replaceChar = replace;
export const replaceStr = replace;
export const replaceFn = replace;
export const replaceChars = replace;
export const replacenChar = replacen;
export const replacenStr = replacen;
export const replacenFn = replacen;
export const replacenChars = replacen;

function cased(value: string, output: string): RustString {
	let prefixUnits = 0;
	for (const character of value) {
		if (character.codePointAt(0) === undefined || (character.codePointAt(0) ?? 128) > 127) break;
		prefixUnits += character.length;
	}
	let result = new RustString(output.slice(0, prefixUnits), textLength(output.slice(0, prefixUnits)), textLength(value));
	for (const character of output.slice(prefixUnits)) result = push(result, character);
	return result;
}

export function toUppercase(value: string): RustString { return cased(value, upperPrimitive(value)); }
export function toLowercase(value: string): RustString { return cased(value, lowerPrimitive(value)); }
export function toAsciiUppercase(value: string): RustString { const text = asciiUpperPrimitive(value); return new RustString(text, textLength(text), textLength(value)); }
export function toAsciiLowercase(value: string): RustString { const text = asciiLowerPrimitive(value); return new RustString(text, textLength(text), textLength(value)); }

export function repeat(value: string, count: Count): RustString {
	const text = repeatPrimitive(value, Number(exactCount(count)));
	const length = checkedByteCapacity(textLength(text));
	return length === 0 ? newString() : new RustString(text, length, length);
}

function texts(values: Slice<string | RustString>): string[] {
	const result: string[] = [];
	for (const value of values) result.push(typeof value === "string" ? value : value.text);
	return result;
}

export function concat(values: Slice<string>): RustString;
export function concat(values: Slice<RustString>): RustString;
export function concat(values: Slice<string | RustString>): RustString { return joined(values, ""); }
export function concatBorrowed<T>(
	values: Slice<T>, borrowing: { borrow: (value: T) => string },
): RustString {
	const borrowed: string[] = [];
	for (const value of values) borrowed.push(borrowing.borrow(value));
	return joined(borrowed, "");
}
export function join(values: Slice<string>, separator: string): RustString;
export function join(values: Slice<RustString>, separator: string): RustString;
export function join(values: Slice<string | RustString>, separator: string): RustString {
	return joined(values, separator);
}
export function joinBorrowed<T>(
	values: Slice<T>, separator: string, borrowing: { borrow: (value: T) => string },
): RustString {
	const borrowed: string[] = [];
	for (const value of values) borrowed.push(borrowing.borrow(value));
	return joined(borrowed, separator);
}

function joined(values: Slice<string | RustString>, separator: string): RustString {
	const parts = texts(values);
	const text = parts.join(separator);
	const length = checkedByteCapacity(textLength(text));
	return new RustString(text, length, length);
}
