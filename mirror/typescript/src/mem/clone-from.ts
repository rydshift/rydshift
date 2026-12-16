import type { Location } from "../lang/location.ts";
import { isRef, ref, type Ref } from "../lang/ref.ts";
import { stdAt } from "../lang/std-site.ts";
import { BOX_CLONE_FROM_VALUE, BOX_CLONE_VALUE, CLONE_FROM_CLONE } from "../lang/std-locations.ts";
import type { Clone } from "../lang/traits.ts";
import { replaceThrough } from "./mem.ts";

/**
 * `clone_from` of `source` over the place `target` by `record`: its own, handed `at`, or the
 * provided one, the clone written over the place and what it held dropped by `dropValue`.
 */
export function cloneFromThrough<T>(
	record: Clone<T>,
	target: T | Ref<T>,
	source: T,
	at: Location | undefined,
	dropValue?: (value: T) => void,
): undefined {
	const own = record.cloneFrom;
	if (own !== undefined) return own(target, source, at);
	return replacedByClone(record, target, source, dropValue, stdAt(CLONE_FROM_CLONE));
}

/** The clone of `source` written over the place `target`, and what it held dropped by `dropValue`. */
export function replacedByClone<T>(
	record: Clone<T>,
	target: T | Ref<T>,
	source: T,
	dropValue?: (value: T) => void,
	at?: Location,
): undefined {
	const replaced = replaceThrough(target, record.clone(source, at));
	dropValue?.(replaced);
	return undefined;
}

/**
 * The place of what the value at `target` holds: through a reference, read by `read` and written
 * back whole by `write`; in an object held in place, the object's own.
 */
export function heldPlace<O, T>(
	target: O | Ref<O>,
	read: (value: O) => T,
	write: (held: T) => O,
): T | Ref<T> {
	if (!isRef(target)) return read(target);
	return ref(() => read(target.v), (held: T) => {
		target.v = write(held);
	});
}

/** What the place `target` holds now. */
export function placed<T>(target: T | Ref<T>): T {
	return isRef(target) ? target.v : target;
}

/** `Clone` of a type that derives it around `inner`, whose `clone_from` is the provided one. */
export function CloneProvided<T>(inner: Clone<T>): Clone<T> {
	return { clone: (value, at) => inner.clone(value, at) };
}

/** `Clone` of a box, which is the value it holds: Rust's `clone_from`, the value's in place. */
export function CloneBox<T>(inner: Clone<T>, dropInner?: (value: T) => void): Clone<T> {
	return {
		clone: (value) => inner.clone(value, stdAt(BOX_CLONE_VALUE)),
		cloneFrom: (target, source) => cloneFromThrough(inner, target, source, stdAt(BOX_CLONE_FROM_VALUE), dropInner),
	};
}
