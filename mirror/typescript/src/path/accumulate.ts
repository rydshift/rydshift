// What `Extend` and `FromIterator` make of operating-system text and paths: each item viewed as
// its bytes, then pushed, as Rust's `push` takes it, and dropped once it is pushed.

import type { Cow } from "../borrow/cow.ts";
import { consume, consumeForEach } from "../iter/consume.ts";
import { isPresent, owning } from "../iter/iter.ts";
import { from } from "../iter/sources.ts";
import { type StdSite } from "../lang/std-site.ts";
import {
	OS_STRING_EXTEND_COWS_NEXT,
	OS_STRING_EXTEND_STRINGS_NEXT,
	OS_STRING_EXTEND_STRS_NEXT,
	OS_STRING_FROM_COWS_NEXT,
	OS_STRING_FROM_STRINGS_NEXT,
	OS_STRING_FROM_STRS_NEXT,
	PATH_BUF_EXTEND_FOR_EACH,
} from "../lang/std-locations.ts";
import { unwrapSome } from "../option/option.ts";
import { newOsString, type OsBytes, push, toOsString } from "./os-str.ts";
import { pushPath } from "./path.ts";

/** Each item's bytes pushed, stepped by a `for` loop at `site`. */
function extendStepped<T>(bytes: OsBytes, items: Iterable<T>, view: (item: T) => readonly number[], site: StdSite, dropItem?: (item: T) => void): undefined {
	return consume(items, (item) => {
		push(bytes, view(item));
		dropItem?.(item);
	}, undefined, site);
}

/** `OsString::extend` of borrows, of buffers and of cows: each item's bytes pushed. */
export const extendViewed = <T>(bytes: OsBytes, items: Iterable<T>, view: (item: T) => readonly number[], dropItem?: (item: T) => void): undefined =>
	extendStepped(bytes, items, view, OS_STRING_EXTEND_STRS_NEXT, dropItem);
export const extendViewedOwned = <T>(bytes: OsBytes, items: Iterable<T>, view: (item: T) => readonly number[], dropItem?: (item: T) => void): undefined =>
	extendStepped(bytes, items, view, OS_STRING_EXTEND_STRINGS_NEXT, dropItem);
export const extendViewedCows = <T>(bytes: OsBytes, items: Iterable<T>, view: (item: T) => readonly number[], dropItem?: (item: T) => void): undefined =>
	extendStepped(bytes, items, view, OS_STRING_EXTEND_COWS_NEXT, dropItem);

/** `PathBuf::extend`: each item pushed as a path by a `for_each`. */
export function extendPathsViewed<T>(bytes: OsBytes, items: Iterable<T>, view: (item: T) => readonly number[], dropItem?: (item: T) => void): undefined {
	return consumeForEach(items, (item) => {
		pushPath(bytes, view(item));
		dropItem?.(item);
	}, PATH_BUF_EXTEND_FOR_EACH);
}

/** `PathBuf::from_iter`: an empty buffer extended. */
export function collectPaths<T>(items: Iterable<T>, view: (item: T) => readonly number[], dropItem?: (item: T) => void): OsBytes {
	const bytes = newOsString();
	extendPathsViewed(bytes, items, view, dropItem);
	return bytes;
}

/** `OsString::from_iter` of borrows: an empty buffer, each pushed by its own `for` loop. */
export function collectViewed<T>(items: Iterable<T>, view: (item: T) => readonly number[]): OsBytes {
	const bytes = newOsString();
	extendStepped(bytes, items, view, OS_STRING_FROM_STRS_NEXT);
	return bytes;
}

/** The first item, taken at `site`, made the buffer by `owned`, extended by the rest at `rest`. */
function extendedFirst<T>(items: Iterable<T>, owned: (item: T) => OsBytes, view: (item: T) => readonly number[], site: StdSite, rest: StdSite): OsBytes {
	const iterator = from(items);
	const first = owning(iterator, () => iterator.next(site));
	if (!isPresent(first)) {
		iterator.drop();
		return newOsString();
	}
	const bytes = owned(unwrapSome(first));
	extendStepped(bytes, iterator, view, rest);
	return bytes;
}

/** `OsString::from_iter` of buffers: the first is the buffer, extended by the rest. */
export function collectOwned(items: Iterable<OsBytes>): OsBytes {
	return extendedFirst(items, (item) => item, (item) => item, OS_STRING_FROM_STRINGS_NEXT, OS_STRING_EXTEND_STRINGS_NEXT);
}

/** `OsString::from_iter` of `Cow`s: the first owned, or a copy of the first borrowed, extended. */
export function collectCows(items: Iterable<Cow<readonly number[], OsBytes>>): OsBytes {
	return extendedFirst(
		items,
		(item) => item.tag === "Owned" ? item[0] : toOsString(item[0]),
		(item) => item[0],
		OS_STRING_FROM_COWS_NEXT,
		OS_STRING_EXTEND_COWS_NEXT,
	);
}
