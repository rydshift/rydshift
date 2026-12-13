// The functions of an option a program changes in place: what it lends of its payload, what it
// takes out of it, and what it puts in.
import { calledOnce } from "../lang/called-once.ts";
import { drop as dropClosure, type Glue } from "../lang/closure.ts";
import { type Ref, ref } from "../lang/ref.ts";
import type { Default } from "../lang/traits.ts";
import type { ArrayIter } from "../iter/iter.ts";
import { empty, once } from "../iter/sources.ts";
import type { Option } from "./option.ts";
import { some, unwrapSome } from "./option.ts";

/** The place of what the option at `place` holds, which holds something. */
export function payloadRef<T>(place: Ref<Option<T>>): Ref<T> {
	return ref(
		() => unwrapSome(place.v),
		(value) => {
			place.v = some(value);
		},
	);
}

function mutablePayload<T>(place: Ref<Option<T>>, boxed: true): Ref<T>;
function mutablePayload<T>(place: Ref<Option<T>>, boxed: false): T;
function mutablePayload<T>(place: Ref<Option<T>>, boxed: boolean): T | Ref<T> {
	return boxed ? payloadRef(place) : unwrapSome(place.v);
}

export function optionAsMut<T>(place: Ref<Option<T>>, boxed: true): Option<Ref<T>>;
export function optionAsMut<T>(place: Ref<Option<T>>, boxed: false): Option<T>;
export function optionAsMut<T>(
	place: Ref<Option<T>>,
	boxed: boolean,
): Option<T | Ref<T>> {
	if (place.v === null) return null;
	return boxed
		? some(mutablePayload(place, true))
		: some(mutablePayload(place, false));
}

export function optionTakeIf<T>(
	place: Ref<Option<T>>,
	predicate: (inner: Ref<T>) => boolean,
	boxed: true,
): Option<T>;
export function optionTakeIf<T>(
	place: Ref<Option<T>>,
	predicate: (inner: T) => boolean,
	boxed: false,
): Option<T>;
export function optionTakeIf<T>(
	place: Ref<Option<T>>,
	predicate: (inner: T | Ref<T>) => boolean,
	boxed: boolean,
): Option<T> {
	if (place.v === null) {
		dropClosure(predicate);
		return null;
	}
	const matches = boxed
		? calledOnce(predicate, mutablePayload(place, true))
		: calledOnce(predicate, mutablePayload(place, false));
	if (!matches) return null;
	const old = place.v;
	place.v = null;
	return old;
}

export function optionGetOrInsert<T>(
	place: Ref<Option<T>>,
	fallback: T,
	boxed: true,
	drop?: Glue<T>,
): Ref<T>;
export function optionGetOrInsert<T>(
	place: Ref<Option<T>>,
	fallback: T,
	boxed: false,
	drop?: Glue<T>,
): T;
export function optionGetOrInsert<T>(
	place: Ref<Option<T>>,
	fallback: T,
	boxed: boolean,
	drop?: Glue<T>,
): T | Ref<T> {
	if (place.v === null) place.v = some(fallback);
	else drop?.(fallback);
	return boxed ? mutablePayload(place, true) : mutablePayload(place, false);
}

export function optionGetOrInsertWith<T>(
	place: Ref<Option<T>>,
	operation: () => T,
	boxed: true,
): Ref<T>;
export function optionGetOrInsertWith<T>(
	place: Ref<Option<T>>,
	operation: () => T,
	boxed: false,
): T;
export function optionGetOrInsertWith<T>(
	place: Ref<Option<T>>,
	operation: () => T,
	boxed: boolean,
): T | Ref<T> {
	if (place.v !== null) dropClosure(operation);
	else place.v = some(calledOnce(operation));
	return boxed ? mutablePayload(place, true) : mutablePayload(place, false);
}

export function optionGetOrInsertDefault<T>(
	place: Ref<Option<T>>,
	defaultRecord: Default<T>,
	boxed: true,
): Ref<T>;
export function optionGetOrInsertDefault<T>(
	place: Ref<Option<T>>,
	defaultRecord: Default<T>,
	boxed: false,
): T;
export function optionGetOrInsertDefault<T>(
	place: Ref<Option<T>>,
	defaultRecord: Default<T>,
	boxed: boolean,
): T | Ref<T> {
	if (place.v === null) place.v = some(defaultRecord.default());
	return boxed ? mutablePayload(place, true) : mutablePayload(place, false);
}

export function optionInsert<T>(
	place: Ref<Option<T>>,
	value: T,
	boxed: true,
	dropValue?: (value: T) => void,
): Ref<T>;
export function optionInsert<T>(
	place: Ref<Option<T>>,
	value: T,
	boxed: false,
	dropValue?: (value: T) => void,
): T;
export function optionInsert<T>(
	place: Ref<Option<T>>,
	value: T,
	boxed: boolean,
	dropValue?: (value: T) => void,
): T | Ref<T> {
	// As an assignment does, the place holds the new value even where the old one's drop panics.
	const old = place.v;
	try {
		if (old !== null) dropValue?.(unwrapSome<T>(old));
	} finally {
		place.v = some(value);
	}
	return boxed ? mutablePayload(place, true) : mutablePayload(place, false);
}

export function optionIterMut<T>(place: Ref<Option<T>>, boxed: true): ArrayIter<Ref<T>>;
export function optionIterMut<T>(place: Ref<Option<T>>, boxed: false): ArrayIter<T>;
export function optionIterMut<T>(
	place: Ref<Option<T>>,
	boxed: boolean,
): ArrayIter<T | Ref<T>> {
	if (place.v === null) return empty();
	return once(
		boxed ? mutablePayload(place, true) : mutablePayload(place, false),
	);
}

export function take<T>(place: Ref<Option<T>>): Option<T> {
		const old = place.v;
		place.v = null;
		return old;
	}

export function replace<T>(place: Ref<Option<T>>, value: NoInfer<T>): Option<T> {
		const old = place.v;
		place.v = some(value);
		return old;
	}
