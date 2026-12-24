import { isRef, type Ref, ref } from "../lang/ref.ts";
import type { Clone, Debug, Default, Display, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Ordering } from "../cmp/cmp.ts";
import { stdAt } from "../lang/std-site.ts";
import { COW_EQ_VALUE, COW_PARTIAL_CMP_VALUE } from "../lang/std-locations.ts";
import type { Location } from "../lang/location.ts";
import type { RustLayout } from "../slice/sort/rust-layout.ts";
import type { SliceMut } from "../vec/slice-mut.ts";
import { made } from "../vec/capacity.ts";
import { toVec } from "../vec/basics.ts";
import { RustString } from "../string/rust-string.ts";
import { from as fromRustString } from "../string/basics.ts";
import { heldPlace, placed, replacedByClone } from "../mem/clone-from.ts";
import { fixed, unplaced as unplacedRef } from "../ptr/ptr.ts";
import { placedSlice } from "../ptr/slices.ts";
import type { Slice } from "../vec/indexing.ts";
import { cloneInto } from "./clone-into.ts";

/**
 * `alloc::borrow::Cow`: a borrow of `B`, or the value that owns one, which the `ToOwned` of `B`
 * borrows.
 */
export type Cow<B, O> = { tag: "Borrowed"; 0: B } | { tag: "Owned"; 0: O };

/**
 * The record of `ToOwned` of `B`, whose owned form is `O`, with the `Borrow` of `O` as a `B`,
 * which `ToOwned` asks of what it makes, and the glue that drops one. `cloneInto` is the impl's
 * own, where it writes one; the place is a reference, or the object a value held as one is.
 */
export interface ToOwned<B, O> {
	toOwned(value: B): O;
	cloneInto?(value: B, target: O | Ref<O>): undefined;
	readonly owned_0: { borrow(owned: O): B };
	readonly Owned_drop?: ((value: O) => void) | undefined;
}

/** `Deref`: what the `Cow` borrows, or the borrow of what it owns. */
export function deref<B, O>(self: Cow<B, NoInfer<O>>, owned: ToOwned<B, O>): B {
	return borrowed(self, owned);
}

/** `Deref` of a `Cow` whose borrow is the `Ref` of where what it borrows lies: the value of that. */
export function derefHeld<B, O>(self: Cow<Ref<B>, NoInfer<O>>, owned: ToOwned<B, O>): B {
	return self.tag === "Borrowed" ? self[0].v : owned.owned_0.borrow(self[0]);
}

/**
 * `Deref` of a `Cow` generic code holds where it keeps where what it borrows lies: the value of the
 * `Ref` it was handed, or the object, which lies in itself.
 */
export function derefKept<B, O>(self: Cow<B | Ref<B>, NoInfer<O>>, owned: ToOwned<B, O>): B {
	if (self.tag === "Owned") return owned.owned_0.borrow(self[0]);
	const lent = self[0];
	return isRef(lent) ? lent.v : lent;
}

/** The `Cow` `self` of the value its borrow keeps the place of, as generic code over what a `Cow` borrows holds one. */
export function plain<B, O>(self: Cow<Ref<B>, O>): Cow<B, O> {
	return self.tag === "Borrowed" ? { tag: "Borrowed", 0: self[0].v } : self;
}

/**
 * The `Cow` `self` another crate gives, which holds what it borrows by value, as a crate that keeps
 * where that lies holds one: the borrow a `Ref` that refuses to say where it lies.
 */
export function unplaced<B, O>(self: Cow<B, O>): Cow<Ref<B>, O> {
	return self.tag === "Borrowed" ? { tag: "Borrowed", 0: unplacedRef(self[0]) } : self;
}

/**
 * The `Cow` `self` generic code gives where it keeps where what it borrows lies, as code that holds
 * what it borrows by value holds one: the value of a `Ref`, and an object, which lies in itself.
 */
export function plainGiven<B, O>(self: Cow<B | Ref<B>, O>): Cow<B, O> {
	if (self.tag === "Owned") return self;
	const lent = self[0];
	return { tag: "Borrowed", 0: isRef(lent) ? lent.v : lent };
}

/**
 * The `Cow` `self` of a slice as generic code that keeps where what its `Cow` borrows lies takes
 * it: what it borrows placed where its first element lies, of elements `size` bytes each at `align`.
 */
export function placedRow<T, O>(self: Cow<Slice<T>, O>, size: bigint, align: bigint): Cow<Slice<T> | Ref<Slice<T>>, O> {
	return self.tag === "Borrowed" ? { tag: "Borrowed", 0: placedSlice(self[0], size, align) } : self;
}

/** `owned`, the `ToOwned` of a value, as that of a `Cow` whose borrow is the `Ref` of where one lies. */
export function HeldOwned<B, O>(owned: ToOwned<B, O>): ToOwned<Ref<B>, O> {
	return {
		toOwned: (borrow) => owned.toOwned(borrow.v),
		cloneInto: (borrow, target) => cloneInto(owned, borrow.v, target),
		owned_0: { borrow: (value) => fixed(owned.owned_0.borrow(value)) },
		Owned_drop: owned.Owned_drop,
	};
}

/** `to_mut`: what the `Cow` owns, made by `to_owned` of what it borrows first where it borrows. */
export function toMut<B, O>(self: Cow<B, NoInfer<O>>, owned: ToOwned<B, O>): O {
	return own(self, owned);
}

/** `to_mut` of a `Cow` whose owned value is changed through a reference object, which writes it back. */
export function toMutRef<B, O>(self: Cow<B, NoInfer<O>>, owned: ToOwned<B, O>): Ref<O> {
	let current = own(self, owned);
	return ref(() => current, (value: O) => {
		current = value;
		Object.assign(self, { tag: "Owned", 0: value });
	});
}

/** What the `Cow` owns, made by `to_owned` of what it borrows first where it borrows. */
function own<B, O>(self: Cow<B, NoInfer<O>>, owned: ToOwned<B, O>): O {
	if (self.tag === "Owned") return self[0];
	const made = owned.toOwned(self[0]);
	Object.assign(self, { tag: "Owned", 0: made });
	return made;
}

/** `into_owned`: what it owns, or `to_owned` of what it borrows. */
export function intoOwned<B, O>(self: Cow<B, NoInfer<O>>, owned: ToOwned<B, O>): O {
	return self.tag === "Owned" ? self[0] : owned.toOwned(self[0]);
}

/**
 * The vector a `Cow` of a slice converts to: the one it owns, or `to_vec` of what it borrows,
 * made with room for exactly its elements.
 */
export function intoVec<T, L extends RustLayout>(self: Cow<T[] | SliceMut<T>, T[]>, clone: Clone<T>, dropValue?: (value: T) => void, layout?: L): T[] {
	return self.tag === "Owned" ? self[0] : made(toVec(self[0], clone, dropValue), layout);
}

/**
 * The elements a boxed or shared slice made of a `Cow` of a slice holds: those of the vector it
 * owns, or a clone of each it borrows, each called at `site`.
 */
export function intoElements<T>(self: Cow<T[] | SliceMut<T>, T[]>, clone: Clone<T>, dropValue: ((value: T) => void) | undefined, site: Location): T[] {
	return self.tag === "Owned" ? self[0] : toVec(self[0], clone, dropValue, site);
}

export function isBorrowed<B, O>(self: Cow<B, O>): boolean {
	return self.tag === "Borrowed";
}

export function isOwned<B, O>(self: Cow<B, O>): boolean {
	return self.tag === "Owned";
}

/** A borrow of what the `Cow` holds: what it borrows, or the `Borrow` of what it owns. */
function borrowed<B, O>(self: Cow<B, NoInfer<O>>, owned: ToOwned<B, O>): B {
	return self.tag === "Borrowed" ? self[0] : owned.owned_0.borrow(self[0]);
}

/**
 * `Clone`: a borrow stays the borrow; an owned value is `to_owned` of its borrow. Its `clone_from`
 * is Rust's: what one owns cloned into what the other owns, otherwise the clone written over the
 * place and what it owned dropped.
 */
export function Clone<B, O>(owned: ToOwned<B, O>): Clone<Cow<B, O>> {
	const record: Clone<Cow<B, O>> = {
		clone: (value) => value.tag === "Borrowed"
			? { tag: "Borrowed", 0: value[0] }
			: { tag: "Owned", 0: owned.toOwned(borrowed(value, owned)) },
		cloneFrom: (target, source) => {
			const held = placed(target);
			if (held.tag === "Owned" && source.tag === "Owned") {
				const place = heldPlace(
					target,
					(value: Cow<B, O>) => value.tag === "Owned" ? value[0] : held[0],
					(value: O): Cow<B, O> => ({ tag: "Owned", 0: value }),
				);
				return cloneInto(owned, borrowed(source, owned), place);
			}
			return replacedByClone(record, target, source, (replaced: Cow<B, O>) => {
				if (replaced.tag === "Owned") owned.Owned_drop?.(replaced[0]);
			});
		},
	};
	return record;
}

/** `PartialEq`: what each borrows, compared by `B`'s. */
export function PartialEq<B, O, C, P>(inner: PartialEq<B>, owned: ToOwned<B, O>, _right: ToOwned<C, P>): PartialEq<Cow<B, O>> {
	return { eq: (left, right) => inner.eq(borrowed(left, owned), borrowed(right, owned), stdAt(COW_EQ_VALUE)) };
}

export function PartialOrd<B, O>(inner: PartialOrd<B>, owned: ToOwned<B, O>): PartialOrd<Cow<B, O>> {
	return { partialCmp: (left, right): Ordering | null => inner.partialCmp(borrowed(left, owned), borrowed(right, owned), stdAt(COW_PARTIAL_CMP_VALUE)) };
}

export function Ord<B, O>(inner: Ord<B>, owned: ToOwned<B, O>): Ord<Cow<B, O>> {
	return { cmp: (left, right) => inner.cmp(borrowed(left, owned), borrowed(right, owned)) };
}

export function Hash<B, O>(inner: Hash<B>, owned: ToOwned<B, O>): Hash<Cow<B, O>> {
	return { hash: (value, state: Hasher) => inner.hash(borrowed(value, owned), state) };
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

/** Text a `Cow` of `str` is compared with: a `str`, a `String` as text or as an object, or a `Cow`. */
type Text = string | RustString | Ref<string> | Cow<string | Ref<string>, string | RustString>;

function textOf(value: Text): string {
	if (typeof value === "string") return value;
	if (value instanceof RustString) return value.text;
	return "tag" in value ? textOf(value[0]) : value.v;
}

/** The text a `Cow<str>` owns or borrows, moved into an owning text representation. */
export function intoText(value: Cow<string | Ref<string>, string | RustString>): string {
	return textOf(value);
}

/**
 * `String::from` of a `Cow<str>` where a `String` is an object: the string it owns, its buffer and
 * room kept, or one with room for exactly the text it borrows.
 */
export function intoString(value: Cow<string | Ref<string>, string | RustString>): RustString {
	if (value.tag === "Owned" && value[0] instanceof RustString) return value[0];
	return fromRustString(textOf(value));
}

/**
 * `Display` of a `Cow` of `str`, whose `to_string` the standard library specializes to a copy of
 * its text.
 */
export function DisplayText<B extends string | Ref<string>, O extends string | RustString>(
	borrowedDisplay: Display<B>, owned: ToOwned<B, O>, ownedDisplay: Display<O>,
): Display<Cow<B, O>> {
	return {
		...Display(borrowedDisplay, owned, ownedDisplay),
		specToString: (value) => fromRustString(textOf(value)),
	};
}

/**
 * `PartialEq` of a `Cow` of `str` and text of another type, either side first: Rust's impls
 * compare what each dereferences to.
 */
export const PartialEqText: PartialEq<Text, Text> = { eq: (left, right) => textOf(left) === textOf(right) };
