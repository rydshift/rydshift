import { VIEWED, viewing, viewRow } from "../lang/address.ts";
import { assignThrough, deref, isRef, PlacedRef, placeOfRef, ref, type Ref } from "../lang/ref.ts";
import { placedSlice } from "../ptr/slices.ts";
import { moved } from "../vec/capacity.ts";
import type { Slice } from "../vec/indexing.ts";
import { type Cow, plainGiven } from "./cow.ts";
import type { Written } from "./kept-given.ts";
import { narrowed } from "./kept-holders.ts";

/**
 * What a call hands generic code that holds the caller's `Cow`s inside another value, where an
 * impl for every `Cow` keeps where what each borrows lies: each `Cow` a shell of its own placed
 * where its slice lies, so the caller's stays as the caller holds it. What the call owns or is lent
 * by `&mut` is placed where it lies and made the caller's as the call ends; what it shares is
 * copied, each copy lying where what it copies does.
 */

/** What makes each value lent by `&mut` the caller's again as the call ends, last first. */
export type Lending = (() => void)[];

/** What a call lends nothing yet. */
export function lending(): Lending {
	return [];
}

/** How a shell gives back the caller's `Cow`: written where it was lent, or as it was where it is shared. */
class Handing {
	constructor(
		public place: unknown,
		readonly writes: boolean,
		private readonly plain: () => unknown,
	) {}

	back(): unknown {
		if (this.writes) assignThrough(this.place, this.plain());
		return deref(this.place);
	}
}

/** The shells handed out, each with what gives back the caller's `Cow` it was made of. */
const handings = new WeakMap<object, Handing>();

/**
 * The caller's `Cow` `self` of a slice of elements `size` bytes each at `align`, as a shell of its
 * own whose borrow is placed where its first element lies. Generic code that gives it back gives
 * back `self`, with what it wrote in the shell written over it where `writes`: what it owns or is
 * lent by `&mut`, which no other code reaches until the call ends.
 */
export function handedShell<T, O>(self: Cow<Slice<T>, O>, size: bigint, align: bigint, writes: boolean): Cow<Slice<T> | Ref<Slice<T>>, O> {
	const shell: Cow<Slice<T> | Ref<Slice<T>>, O> = self.tag === "Borrowed" ? { tag: "Borrowed", 0: self[0] } : { tag: "Owned", 0: self[0] };
	if (self.tag === "Borrowed") Object.assign(shell, { 0: placedSlice(self[0], size, align) });
	handings.set(viewing(shell, self), new Handing(self, writes, () => plainGiven(shell)));
	return shell;
}

/** The caller's `Cow` a shell generic code gives back was made of, with what it wrote: none where `self` is no shell. */
export function handedBack(self: object): { readonly origin: unknown } | undefined {
	const handing = handings.get(self);
	return handing === undefined ? undefined : { origin: handing.back() };
}

/**
 * A `&mut` the caller lends generic code, `place`: what it refers to placed by `handed`, and made
 * the caller's by `given` as the call ends, however it ends (`returned`). A shell made of a `Cow`
 * it refers to is handed in its place, and written back through `place`.
 */
export function lentMut<T, H>(lending: Lending, place: Ref<T>, handed: (value: T) => H, given: (value: H) => T): Ref<H>;
export function lentMut<T, H>(lending: Lending, place: T | Ref<T>, handed: (value: T) => H, given: (value: H) => T): H | Ref<H>;
export function lentMut<T>(lending: Lending, place: T | Ref<T>, handed: (value: T) => T, given: (value: T) => T): T | Ref<T> {
	const value = deref(place);
	const made = handed(value);
	const shell = typeof made === "object" && made !== null && made !== value ? handings.get(made) : undefined;
	if (shell !== undefined && shell.writes) {
		shell.place = place;
		lending.push(() => {
			given(made);
		});
		return made;
	}
	lendInPlace(lending, place, made, given);
	return place;
}

/**
 * A `&mut` the caller lends generic code, `place`, of a reference, or of a type parameter's value,
 * which may be one: what it refers to placed by `handed` in the place itself, which the callee reads
 * the reference out of, and made the caller's by `given` as the call ends. An object that is its own
 * place is lent as `lentMut` lends it.
 */
export function lentMutRef<T, H>(lending: Lending, place: Ref<T>, handed: (value: T) => H, given: (value: H) => T): Ref<H>;
export function lentMutRef<T, H>(lending: Lending, place: T | Ref<T>, handed: (value: T) => H, given: (value: H) => T): H | Ref<H>;
export function lentMutRef<T>(lending: Lending, place: T | Ref<T>, handed: (value: T) => T, given: (value: T) => T): T | Ref<T> {
	if (!isRef(place)) return lentMut(lending, place, handed, given);
	lendInPlace(lending, place, handed(place.v), given);
	return place;
}

/** Writes `made` through `place`, and what `given` makes of what is there as the call ends. */
function lendInPlace<T>(lending: Lending, place: T | Ref<T>, made: T, given: (value: T) => T): undefined {
	if (made !== deref(place)) assignThrough(place, made);
	lending.push(() => {
		const now = deref(place);
		const back = given(now);
		if (back !== now) assignThrough(place, back);
	});
	return undefined;
}

/** Makes what `lending` was lent the caller's again, the last lent first. */
export function returned(lending: Lending): undefined {
	for (let restore = lending.pop(); restore !== undefined; restore = lending.pop()) restore();
	return undefined;
}

/** A copy of `value`, an object or an array, of the same prototype, lying where `value` does. */
export function handedCopy<V extends object>(value: V): V {
	if (Array.isArray(value)) {
		const array: unknown[] = value;
		// Of the array's own prototype, as a copy of a subclass's array is.
		const copy: V = Object.setPrototypeOf(Array.prototype.slice.call(array), Object.getPrototypeOf(value));
		return viewing(copy, value);
	}
	const copy: V = Object.create(Object.getPrototypeOf(value));
	// A view's mark is left out: a mark is defined once, and `viewing` marks the copy.
	const descriptors = Object.getOwnPropertyDescriptors(value);
	Reflect.deleteProperty(descriptors, VIEWED);
	Object.defineProperties(copy, descriptors);
	return viewing(copy, value);
}

/** A shared vector or array: a copy of each element made by `made`, lying where the elements do, with its room. */
export function handedElements<T, U>(values: T[], made: (value: T) => U): U[] {
	const copy = values.map((value) => made(value));
	moved<T | U>(values, copy);
	viewRow(copy, values, 0);
	return copy;
}

/** A shared slice: a copy of each element it lends made by `made`, lying where they do. */
export function handedSlice<T, U>(slice: Slice<T>, made: (value: T) => U): U[] {
	const array = Array.isArray(slice) ? slice : slice.array;
	const start = Array.isArray(slice) ? 0 : slice.start;
	const end = Array.isArray(slice) ? slice.length : slice.end;
	const copy = array.slice(start, end).map((value) => made(value));
	viewRow(copy, array, start);
	return copy;
}

/** A shared tuple, struct or enum: a copy, with `parts` written over its own. */
export function handedParts<V extends object, G extends object>(value: V, parts: Written<G>): G;
export function handedParts(value: object, parts: object): object {
	return Object.assign(handedCopy(value), parts);
}

/**
 * A shared reference to a value of a type parameter, the `Ref` of its place or the object: a `Ref`
 * of what `made` makes of its value, of the same place, or what `made` makes of the object.
 */
export function handedRef<T, U>(place: T | Ref<T>, made: (value: T) => U): U | Ref<U> {
	if (!isRef(place)) return made(place);
	let value = made(place.v);
	const reading = ref(
		() => value,
		(written: U) => {
			value = written;
		},
	);
	const lying = placeOfRef(place);
	return lying === undefined ? reading : new PlacedRef(reading, lying);
}

/**
 * The `Cow` `self` generic code holds, made the caller's in itself, as the caller's method it calls
 * is lent it: a shell stays the shell, whose caller's `Cow` it gives back as the call ends.
 */
export function plainIn<B, O>(self: Cow<B | Ref<B>, O>): Cow<B, O> {
	if (self.tag === "Borrowed") {
		const lent = self[0];
		if (isRef(lent)) self[0] = lent.v;
	}
	return narrowed(
		self,
		(held: Cow<B | Ref<B>, O>): held is Cow<B, O> => held.tag === "Owned" || !isRef(held[0]),
	);
}
