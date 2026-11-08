import { type Ref, ref } from "../lang/ref.ts";
import type { Clone, Debug, Default, Display, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Ordering } from "../cmp/index.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Location } from "../lang/location.ts";
import type { RustLayout } from "../slice/sort/rust-layout.ts";
import { made } from "../vec/capacity.ts";
import { toVec } from "../vec/basics.ts";

/**
 * `alloc::borrow::Cow` of anything but `str`: a borrow of `B`, or the value that owns one. A
 * borrow of a slice and the vector that owns one are both arrays, and a borrow of a value is the
 * value, so what either holds is read the same way.
 */
export type Cow<B, O> = { tag: "Borrowed"; 0: B } | { tag: "Owned"; 0: O };

/** The record of `ToOwned` of `B`, whose owned form is `O`, with the glue that drops one. */
export interface ToOwned<B, O> {
	toOwned(value: B): O;
	readonly Owned_drop?: ((value: O) => void) | undefined;
}

/** `Deref`: what the `Cow` borrows or owns, borrowed. */
export function deref<B, O>(self: Cow<B, O>): B | O {
	return self[0];
}

/** `to_mut`: what the `Cow` owns, made by `to_owned` of what it borrows first where it borrows. */
export function toMut<B, O>(self: Cow<B, O>, owned: ToOwned<B, O>): O {
	return own(self, owned);
}

/** `to_mut` of a `Cow` whose owned value is changed through a reference object, which writes it back. */
export function toMutRef<B, O>(self: Cow<B, O>, owned: ToOwned<B, O>): Ref<O> {
	let current = own(self, owned);
	return ref(() => current, (value: O) => {
		current = value;
		Object.assign(self, { tag: "Owned", 0: value });
	});
}

/** What the `Cow` owns, made by `to_owned` of what it borrows first where it borrows. */
function own<B, O>(self: Cow<B, O>, owned: ToOwned<B, O>): O {
	if (self.tag === "Owned") return self[0];
	const made = owned.toOwned(self[0]);
	Object.assign(self, { tag: "Owned", 0: made });
	return made;
}

/** `into_owned`: what it owns, or `to_owned` of what it borrows. */
export function intoOwned<B, O>(self: Cow<B, O>, owned: ToOwned<B, O>): O {
	return self.tag === "Owned" ? self[0] : owned.toOwned(self[0]);
}

/**
 * The vector a `Cow` of a slice converts to: the one it owns, or `to_vec` of what it borrows,
 * made with room for exactly its elements.
 */
export function intoVec<T>(self: Cow<T[], T[]>, clone: Clone<T>, dropValue?: (value: T) => void, layout?: RustLayout): T[] {
	return self.tag === "Owned" ? self[0] : made(toVec(self[0], clone, dropValue), layout);
}

/**
 * The elements a boxed or shared slice made of a `Cow` of a slice holds: those of the vector it
 * owns, or a clone of each it borrows, each called at `site`.
 */
export function intoElements<T>(self: Cow<T[], T[]>, clone: Clone<T>, dropValue: ((value: T) => void) | undefined, site: Location): T[] {
	return self.tag === "Owned" ? self[0] : toVec(self[0], clone, dropValue, site);
}

export function isBorrowed<B, O>(self: Cow<B, O>): boolean {
	return self.tag === "Borrowed";
}

export function isOwned<B, O>(self: Cow<B, O>): boolean {
	return self.tag === "Owned";
}

/**
 * A borrow of what the `Cow` holds, read as `B`. What owns a `B` borrows as one (`ToOwned` asks
 * `Owned: Borrow<Self>`), and the runtime holds both alike, so the owned type is a `B`.
 */
function borrowed<B, O extends B>(self: Cow<B, O>): B {
	return self[0];
}

/** `Clone`: a borrow stays the borrow; an owned value is `to_owned` of its borrow. */
export function Clone<B, O extends B>(owned: ToOwned<B, O>): Clone<Cow<B, O>> {
	return {
		clone: (value) => value.tag === "Borrowed"
			? { tag: "Borrowed", 0: value[0] }
			: { tag: "Owned", 0: owned.toOwned(borrowed(value)) },
	};
}

/** `PartialEq`: what each borrows, compared by `B`'s. */
export function PartialEq<B, O extends B, C, P>(inner: PartialEq<B>, _left: ToOwned<B, O>, _right: ToOwned<C, P>): PartialEq<Cow<B, O>> {
	return { eq: (left, right) => inner.eq(borrowed(left), borrowed(right), stdLocations().library.cowEqValue) };
}

export function PartialOrd<B, O extends B>(inner: PartialOrd<B>, _owned: ToOwned<B, O>): PartialOrd<Cow<B, O>> {
	return { partialCmp: (left, right): Ordering | null => inner.partialCmp(borrowed(left), borrowed(right), stdLocations().library.cowPartialCmpValue) };
}

export function Ord<B, O extends B>(inner: Ord<B>, _owned: ToOwned<B, O>): Ord<Cow<B, O>> {
	return { cmp: (left, right) => inner.cmp(borrowed(left), borrowed(right)) };
}

export function Hash<B, O extends B>(inner: Hash<B>, _owned: ToOwned<B, O>): Hash<Cow<B, O>> {
	return { hash: (value, state: Hasher) => inner.hash(borrowed(value), state) };
}

/** `Debug`: what it borrows by `B`'s, what it owns by the owned type's. */
export function Debug<B, O>(borrowedDebug: Debug<B>, _owned: ToOwned<B, O>, ownedDebug: Debug<O>): Debug<Cow<B, O>> {
	return {
		fmt: (value, formatter: Formatter) => value.tag === "Borrowed"
			? borrowedDebug.fmt(value[0], formatter)
			: ownedDebug.fmt(value[0], formatter),
	};
}

export function Display<B, O>(borrowedDisplay: Display<B>, _owned: ToOwned<B, O>, ownedDisplay: Display<O>): Display<Cow<B, O>> {
	return {
		fmt: (value, formatter: Formatter) => value.tag === "Borrowed"
			? borrowedDisplay.fmt(value[0], formatter)
			: ownedDisplay.fmt(value[0], formatter),
	};
}

/** `Default`: the owned type's default, owned. */
export function Default<B, O>(_owned: ToOwned<B, O>, ownedDefault: Default<O>): Default<Cow<B, O>> {
	return { default: () => ({ tag: "Owned", 0: ownedDefault.default() }) };
}
