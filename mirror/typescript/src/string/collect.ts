import { isPresent, Iter } from "../iter/iter.ts";
import { fold } from "../iter/consumers.ts";
import { from } from "../iter/sources.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/index.ts";
import { err, ok } from "../result/result.ts";
import { newString, push, pushStr, reserve } from "./basics.ts";
import { RustString } from "./rust-string.ts";
import { textLength } from "../str/utf8.ts";

/** `Extend<char>`, which reserves the iterator's lower bound first. */
export function extendChars(value: RustString, items: Iterable<string>): RustString {
	const iterator = from(items);
	const reserved = reserve(value, iterator.sizeHint()[0]);
	return fold(iterator, reserved, (result, character) => push(result, character));
}
type StrView = string | { tag: "Borrowed"; 0: string } | { tag: "Owned"; 0: RustString };

function viewedText(value: StrView): string {
	if (typeof value === "string") return value;
	return value.tag === "Borrowed" ? value[0] : value[0].text;
}

export function extendStrs(value: RustString, items: Iterable<StrView>): RustString {
	return fold(from(items), value, (result, text) => pushStr(result, viewedText(text)));
}
/** `Extend<&str>` of an array of them, which reserves for all of them at once. */
export function extendStrArray(value: RustString, items: readonly string[]): RustString {
	let additional = 0;
	for (const text of items) additional += textLength(text);
	return items.reduce((result, text) => pushStr(result, text), reserve(value, additional));
}
export function extendStrings(value: RustString, items: Iterable<RustString>): RustString {
	return fold(from(items), value, (result, text) => pushStr(result, text.text));
}

export function collectChars(items: Iter<string>): RustString { return extendChars(newString(), items); }
export function collectStrs(items: Iter<StrView>): RustString { return extendStrs(newString(), items); }
export function collectStrings(items: Iter<RustString>): RustString {
	const first = items.next();
	if (!isPresent(first)) { items.drop(); return newString(); }
	return extendStrings(unwrapSome(first), items);
}

function collectOption<T>(items: Iter<Option<T>>, collect: (items: Iter<T>) => RustString): Option<RustString> {
	const values: T[] = [];
	while (true) {
		const next = items.next();
		if (!isPresent(next)) { items.drop(); return collect(new ZeroLowerIter(values)); }
		const item = unwrapSome(next);
		if (item === null) { items.drop(); return null; }
		values.push(unwrapSome<T>(item));
	}
}

function collectResult<T, E>(items: Iter<Result<T, E>>, collect: (items: Iter<T>) => RustString): Result<RustString, E> {
	const values: T[] = [];
	while (true) {
		const next = items.next();
		if (!isPresent(next)) { items.drop(); return ok(collect(new ZeroLowerIter(values))); }
		const item = unwrapSome(next);
		if (!item.ok) { items.drop(); return err(item.error); }
		values.push(item.value);
	}
}

/** A `try_process` shunt has no lower size-hint bound. */
class ZeroLowerIter<T> extends Iter<T> {
	readonly values: readonly T[];
	readonly source: Iterator<T>;
	remaining: number;
	constructor(values: readonly T[]) { super(); this.values = values; this.source = values.values(); this.remaining = values.length; }
	next(): Option<T> {
		const step = this.source.next();
		if (step.done) return null;
		this.remaining -= 1;
		return some(step.value);
	}
	override sizeHint(): [number, Option<number>] { return [0, this.remaining]; }
}

export const collectOptionChars = (items: Iter<Option<string>>): Option<RustString> => collectOption(items, collectChars);
export const collectOptionStrs = (items: Iter<Option<string>>): Option<RustString> => collectOption(items, collectStrs);
export const collectOptionStrings = (items: Iter<Option<RustString>>): Option<RustString> => collectOption(items, collectStrings);
export const collectResultChars = <E>(items: Iter<Result<string, E>>): Result<RustString, E> => collectResult(items, collectChars);
export const collectResultStrs = <E>(items: Iter<Result<string, E>>): Result<RustString, E> => collectResult(items, collectStrs);
export const collectResultStrings = <E>(items: Iter<Result<RustString, E>>): Result<RustString, E> => collectResult(items, collectStrings);
