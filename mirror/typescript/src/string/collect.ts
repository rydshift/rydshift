// `String`'s `Extend` and `FromIterator` of each kind of text item, as Rust's grows the string:
// characters after the hint reserves for them, and text, boxes, strings and cows by a `for_each`
// of each impl's own; strings and cows collected take the first of them, which the rest extend.
// An extend writes the string's place as it grows, so a panic leaves what was pushed. Options and
// results of them are collected through the shunt `try_process` collects through.

import { Iter, isPresent, owning } from "../iter/iter.ts";
import { consumeForEach } from "../iter/consume.ts";
import { from } from "../iter/sources.ts";
import { ShuntIter, optionStep, resultStep, shunted } from "../iter/shunt.ts";
import { cell, isRef, type Ref } from "../lang/ref.ts";
import { stdAt, type StdSite } from "../lang/std-site.ts";
import {
	STRING_EXTEND_BOXES_FOR_EACH,
	STRING_EXTEND_CHARS_FOR_EACH,
	STRING_EXTEND_COWS_FOR_EACH,
	STRING_EXTEND_SIZE_HINT,
	STRING_EXTEND_STRINGS_FOR_EACH,
	STRING_EXTEND_STRS_FOR_EACH,
	STRING_FROM_COWS_NEXT,
	STRING_FROM_STRINGS_NEXT,
} from "../lang/std-locations.ts";
import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { from as fromText, newString, push, pushStr, reserve } from "./basics.ts";
import { RustString } from "./rust-string.ts";
import { textLength } from "../str/utf8.ts";
import type { Count } from "../vec/capacity.ts";

/** Text an item is: a box of it, in a crate that reads where text lies, is the cell of it. */
type StrView = string | Ref<string> | { tag: "Borrowed"; 0: string } | { tag: "Owned"; 0: RustString };

function viewedText(value: StrView): string {
	if (typeof value === "string") return value;
	if (isRef<unknown>(value)) return value.v;
	return value.tag === "Borrowed" ? value[0] : value[0].text;
}

/** `Extend<char>`: the iterator's lower bound reserved, then each pushed by a `for_each`. */
export function extendChars(place: Ref<RustString>, items: Iterable<string>): undefined {
	const iterator = from(items);
	const hint = owning(iterator, () => iterator.sizeHint(stdAt(STRING_EXTEND_SIZE_HINT))[0]);
	place.v = reserve(place.v, hint);
	return consumeForEach(iterator, (character) => {
		place.v = push(place.v, character);
	}, STRING_EXTEND_CHARS_FOR_EACH);
}

/** `extend_reserve` of characters: the string's `reserve`. */
export function extendReserveChars(place: Ref<RustString>, additional: Count): undefined {
	place.v = reserve(place.v, additional);
	return undefined;
}

/** Each part of text pushed by a `for_each`, which the impl of its kind calls at `site`. */
function extendTexts(place: Ref<RustString>, items: Iterable<StrView>, site: StdSite): undefined {
	return consumeForEach(items, (text) => {
		place.v = pushStr(place.v, viewedText(text));
	}, site);
}

export const extendStrs = (place: Ref<RustString>, items: Iterable<StrView>): undefined => extendTexts(place, items, STRING_EXTEND_STRS_FOR_EACH);
export const extendBoxes = (place: Ref<RustString>, items: Iterable<StrView>): undefined => extendTexts(place, items, STRING_EXTEND_BOXES_FOR_EACH);
export const extendCows = (place: Ref<RustString>, items: Iterable<StrView>): undefined => extendTexts(place, items, STRING_EXTEND_COWS_FOR_EACH);

export function extendStrings(place: Ref<RustString>, items: Iterable<RustString>): undefined {
	return consumeForEach(items, (text) => {
		place.v = pushStr(place.v, text.text);
	}, STRING_EXTEND_STRINGS_FOR_EACH);
}

/** `Extend<&str>` of an array of them, which reserves for all of them at once. */
export function extendStrArray(place: Ref<RustString>, items: readonly string[]): undefined {
	let additional = 0;
	for (const text of items) additional += textLength(text);
	place.v = reserve(place.v, additional);
	for (const text of items) place.v = pushStr(place.v, text);
	return undefined;
}

/** An empty string, extended by `extend`, as each `FromIterator` but those of strings and cows. */
function extendedNew<T>(items: Iter<T>, extend: (place: Ref<RustString>, items: Iter<T>) => undefined): RustString {
	const place = cell(newString());
	extend(place, items);
	return place.v;
}

export const collectChars = (items: Iter<string>): RustString => extendedNew(items, extendChars);
export const collectStrs = (items: Iter<StrView>): RustString => extendedNew(items, extendStrs);
export const collectBoxes = (items: Iter<StrView>): RustString => extendedNew(items, extendBoxes);

/** `FromIterator<String>`: the first string, which the rest extend. */
export function collectStrings(items: Iter<RustString>): RustString {
	const first = owning(items, () => items.next(STRING_FROM_STRINGS_NEXT));
	if (!isPresent(first)) {
		items.drop();
		return newString();
	}
	const place = cell(unwrapSome(first));
	extendStrings(place, items);
	return place.v;
}

/**
 * `FromIterator<Cow<str>>`: the first cow made owned, which the rest extend. A borrow made owned
 * has room for exactly its text, as `to_owned` allocates.
 */
export function collectCows(items: Iter<StrView>): RustString {
	const first = owning(items, () => items.next(STRING_FROM_COWS_NEXT));
	if (!isPresent(first)) {
		items.drop();
		return newString();
	}
	const owned = unwrapSome(first);
	const place = cell(typeof owned !== "string" && !isRef<unknown>(owned) && owned.tag === "Owned" ? owned[0] : fromText(viewedText(owned)));
	extendCows(place, items);
	return place.v;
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
export const collectOptionBoxes = (items: Iter<Option<StrView>>): Option<RustString> => collectOption(items, collectBoxes);
export const collectOptionStrings = (items: Iter<Option<RustString>>): Option<RustString> => collectOption(items, collectStrings);
export const collectOptionCows = (items: Iter<Option<StrView>>): Option<RustString> => collectOption(items, collectCows);
export const collectResultChars = <E>(items: Iter<Result<string, E>>): Result<RustString, E> => collectResult(items, collectChars);
export const collectResultStrs = <E>(items: Iter<Result<StrView, E>>): Result<RustString, E> => collectResult(items, collectStrs);
export const collectResultBoxes = <E>(items: Iter<Result<StrView, E>>): Result<RustString, E> => collectResult(items, collectBoxes);
export const collectResultStrings = <E>(items: Iter<Result<RustString, E>>): Result<RustString, E> => collectResult(items, collectStrings);
export const collectResultCows = <E>(items: Iter<Result<StrView, E>>): Result<RustString, E> => collectResult(items, collectCows);
