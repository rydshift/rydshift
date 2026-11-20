// `String`'s `Extend` and `FromIterator` of each kind of text item, as Rust's grows the string:
// characters after the hint reserves for them, text as it comes, and strings and cows of text by
// the first of them, which the rest extend. Options and results of them are collected through
// the shunt `try_process` collects through.

import { Iter, isPresent } from "../iter/iter.ts";
import { from } from "../iter/sources.ts";
import { ShuntIter, optionStep, resultStep, shunted } from "../iter/shunt.ts";
import { stdAt } from "../lang/std-site.ts";
import { ITERATOR_FOR_EACH_FOLD, STRING_EXTEND_SIZE_HINT, STRING_FROM_COWS_NEXT, STRING_FROM_STRINGS_NEXT } from "../lang/std-locations.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/index.ts";
import { newString, push, pushStr, reserve } from "./basics.ts";
import { RustString } from "./rust-string.ts";
import { textLength } from "../str/utf8.ts";

type StrView = string | { tag: "Borrowed"; 0: string } | { tag: "Owned"; 0: RustString };

function viewedText(value: StrView): string {
	if (typeof value === "string") return value;
	return value.tag === "Borrowed" ? value[0] : value[0].text;
}

/** `Extend<char>`: the iterator's lower bound reserved, then each pushed by a `for_each`. */
export function extendChars(value: RustString, items: Iterable<string>): RustString {
	const iterator = from(items);
	const reserved = reserve(value, iterator.sizeHint(stdAt(STRING_EXTEND_SIZE_HINT))[0]);
	return iterator.fold(reserved, (result, character) => push(result, character), undefined, stdAt(ITERATOR_FOR_EACH_FOLD));
}

/** `Extend` of text, a cow of it among them: each pushed by a `for_each`. */
export function extendStrs(value: RustString, items: Iterable<StrView>): RustString {
	return from(items).fold(value, (result, text) => pushStr(result, viewedText(text)), undefined, stdAt(ITERATOR_FOR_EACH_FOLD));
}

/** `Extend<&str>` of an array of them, which reserves for all of them at once. */
export function extendStrArray(value: RustString, items: readonly string[]): RustString {
	let additional = 0;
	for (const text of items) additional += textLength(text);
	return items.reduce((result, text) => pushStr(result, text), reserve(value, additional));
}

export function extendStrings(value: RustString, items: Iterable<RustString>): RustString {
	return from(items).fold(value, (result, text) => pushStr(result, text.text), undefined, stdAt(ITERATOR_FOR_EACH_FOLD));
}

export function collectChars(items: Iter<string>): RustString {
	return extendChars(newString(), items);
}

export function collectStrs(items: Iter<StrView>): RustString {
	return extendStrs(newString(), items);
}

/** `FromIterator<String>`: the first string, which the rest extend. */
export function collectStrings(items: Iter<RustString>): RustString {
	const first = items.next(STRING_FROM_STRINGS_NEXT);
	if (!isPresent(first)) {
		items.drop();
		return newString();
	}
	return extendStrings(unwrapSome(first), items);
}

/** `FromIterator<Cow<str>>`: the first cow made owned, which the rest extend. */
export function collectCows(items: Iter<StrView>): RustString {
	const first = items.next(STRING_FROM_COWS_NEXT);
	if (!isPresent(first)) {
		items.drop();
		return newString();
	}
	const owned = unwrapSome(first);
	const text = typeof owned !== "string" && owned.tag === "Owned" ? owned[0] : pushStr(newString(), viewedText(owned));
	return extendStrs(text, items);
}

function collectOption<T>(items: Iter<Option<T>>, collect: (items: Iter<T>) => RustString): Option<RustString> {
	const made = shunted(new ShuntIter(items, optionStep<T>), collect);
	return made.stopped ? null : some(made.built);
}

function collectResult<T, E>(items: Iter<Result<T, E>>, collect: (items: Iter<T>) => RustString): Result<RustString, E> {
	const made = shunted(new ShuntIter(items, resultStep<T, E>), collect);
	return made.stopped ? made.residual : { ok: true, value: made.built };
}

export const collectOptionChars = (items: Iter<Option<string>>): Option<RustString> => collectOption(items, collectChars);
export const collectOptionStrs = (items: Iter<Option<StrView>>): Option<RustString> => collectOption(items, collectStrs);
export const collectOptionStrings = (items: Iter<Option<RustString>>): Option<RustString> => collectOption(items, collectStrings);
export const collectOptionCows = (items: Iter<Option<StrView>>): Option<RustString> => collectOption(items, collectCows);
export const collectResultChars = <E>(items: Iter<Result<string, E>>): Result<RustString, E> => collectResult(items, collectChars);
export const collectResultStrs = <E>(items: Iter<Result<StrView, E>>): Result<RustString, E> => collectResult(items, collectStrs);
export const collectResultStrings = <E>(items: Iter<Result<RustString, E>>): Result<RustString, E> => collectResult(items, collectStrings);
export const collectResultCows = <E>(items: Iter<Result<StrView, E>>): Result<RustString, E> => collectResult(items, collectCows);
