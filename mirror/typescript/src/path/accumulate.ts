// What `Extend` and `FromIterator` make of operating-system text and paths: each item viewed as
// its bytes, then pushed, as Rust's `push` takes it, and dropped once it is pushed.

import type { Cow } from "../borrow/cow.ts";
import { consume } from "../iter/consume.ts";
import { newOsString, type OsBytes, push, toOsString } from "./os-str.ts";
import { pushPath } from "./path.ts";

/** `OsString::extend`: each item's bytes pushed. */
export function extendViewed<T>(bytes: OsBytes, items: Iterable<T>, view: (item: T) => readonly number[], dropItem?: (item: T) => void): undefined {
	return consume(items, (item) => {
		push(bytes, view(item));
		dropItem?.(item);
	});
}

/** `PathBuf::extend`: each item pushed as a path. */
export function extendPathsViewed<T>(bytes: OsBytes, items: Iterable<T>, view: (item: T) => readonly number[], dropItem?: (item: T) => void): undefined {
	return consume(items, (item) => {
		pushPath(bytes, view(item));
		dropItem?.(item);
	});
}

/** `PathBuf::from_iter`: an empty buffer extended. */
export function collectPaths<T>(items: Iterable<T>, view: (item: T) => readonly number[], dropItem?: (item: T) => void): OsBytes {
	const bytes = newOsString();
	extendPathsViewed(bytes, items, view, dropItem);
	return bytes;
}

/** `OsString::from_iter` of borrows: an empty buffer extended. */
export function collectViewed<T>(items: Iterable<T>, view: (item: T) => readonly number[]): OsBytes {
	const bytes = newOsString();
	extendViewed(bytes, items, view);
	return bytes;
}

/** `OsString::from_iter` of buffers: the first is the buffer, extended by the rest. */
export function collectOwned(items: Iterable<OsBytes>): OsBytes {
	let first: OsBytes | null = null;
	consume(items, (item) => {
		if (first === null) first = item;
		else push(first, item);
	});
	return first ?? newOsString();
}

/** `OsString::from_iter` of `Cow`s: the first owned, or a copy of the first borrowed, extended. */
export function collectCows(items: Iterable<Cow<readonly number[], OsBytes>>): OsBytes {
	let first: OsBytes | null = null;
	consume(items, (item) => {
		if (first === null) first = item.tag === "Owned" ? item[0] : toOsString(item[0]);
		else push(first, item[0]);
	});
	return first ?? newOsString();
}
