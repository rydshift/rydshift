import type { Ordering } from "../cmp/cmp.ts";
import { EQUAL } from "../cmp/ordering.ts";
import type { Formatter } from "../fmt/fmt.ts";
import { objectPointer } from "../fmt/pointer.ts";
import type { Hasher } from "../hash/hash.ts";
import { address as objectAddress } from "../lang/address.ts";
import type { Debug, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Rc } from "../rc/rc.ts";
import { countedAddress } from "./pointer-traits.ts";
import { address, ordered } from "./ptr.ts";

/** A pointer to a trait object of a callable: the callable, which is an object of its own. */
type Callable = object | null;

/** The vtable of each type a callable trait object is made of, under each trait, by name. */
const vtables = new Map<string, object>();

/** The vtable each callable was made a trait object with. */
const madeWith = new WeakMap<object, object>();

/**
 * `callable` made a trait object of `trait`, of the type whose identity is `identity`: it is called
 * through the vtable of that type and trait, the same for every value of the type.
 */
export function callableObject<T extends object>(callable: T, identity: string, trait: string): T {
	const name = `${identity} ${trait}`;
	let vtable = vtables.get(name);
	if (vtable === undefined) {
		vtable = {};
		vtables.set(name, vtable);
	}
	madeWith.set(callable, vtable);
	return callable;
}

/**
 * `shared`, an `Rc` or an `Arc` of a callable made a trait object of `trait`: the vtable is the
 * callable's, which every clone of the pointer shares.
 */
export function countedCallableObject<T extends Rc<object>>(shared: T, identity: string, trait: string): T {
	callableObject(shared.value, identity, trait);
	return shared;
}

/** The vtable of each trait of functions the vtable of a trait object holds, by trait. */
const held = new WeakMap<object, Map<string, object>>();

/**
 * `callable`, the data of a trait object whose vtable is `source`, made a trait object of `trait`,
 * a supertrait of the object's: it is called through the vtable `source` holds for that trait.
 */
export function callableUpcast<T extends object>(callable: T, source: object, trait: string): T {
	let traits = held.get(source);
	if (traits === undefined) {
		traits = new Map();
		held.set(source, traits);
	}
	let vtable = traits.get(trait);
	if (vtable === undefined) {
		vtable = {};
		traits.set(trait, vtable);
	}
	madeWith.set(callable, vtable);
	return callable;
}

/** The address of the vtable a pointer to a callable trait object carries beside its data. */
function vtableAddress(target: Callable): bigint {
	if (target === null) return 0n;
	const vtable = madeWith.get(target);
	if (vtable === undefined) throw new Error("rydshift: a callable trait object made with no vtable");
	return objectAddress(vtable);
}

function callableOrdered(left: Callable, right: Callable): Ordering {
	const data = ordered(address(left), address(right));
	return data === EQUAL ? ordered(vtableAddress(left), vtableAddress(right)) : data;
}

/** `ptr::eq` of pointers to callable trait objects: the same callable, through the same vtable. */
export function callableEq(left: Callable, right: Callable): boolean {
	return callableOrdered(left, right) === EQUAL;
}

const CALLABLE_POINTER: Debug<Callable> = {
	fmt: (target: Callable, formatter: Formatter) => objectPointer(formatter, address(target), vtableAddress(target)),
};

const COUNTED_CALLABLE_POINTER: Debug<Rc<object>> = {
	fmt: (shared: Rc<object>, formatter: Formatter) =>
		objectPointer(formatter, countedAddress(shared), vtableAddress(shared.value)),
};

const CALLABLE_PARTIAL_EQ: PartialEq<Callable> = {
	isEq: true,
	eq: callableEq,
};

// An `Ord` hands no `max`, `min` or `clamp`, which would give back the pointer type.
const CALLABLE_ORD: Ord<never> = { cmp: callableOrdered };

const CALLABLE_PARTIAL_ORD: PartialOrd<Callable> = { partialCmp: callableOrdered };

const CALLABLE_HASH: Hash<Callable> = {
	hash: (target: Callable, state: Hasher) => {
		state.writeUsize(address(target));
		return state.writeUsize(vtableAddress(target));
	},
};

/** `fmt::Pointer` and `Debug` of a pointer to a callable trait object: its address and its vtable's. */
export function CallablePointer<T extends Callable>(): Debug<T> {
	return CALLABLE_POINTER;
}

/** `fmt::Pointer` of an `Rc` or an `Arc` of a callable trait object. */
export function CountedCallablePointer<T extends Rc<object>>(): Debug<T> {
	return COUNTED_CALLABLE_POINTER;
}

export function CallablePartialEq<T extends Callable>(): PartialEq<T> {
	return CALLABLE_PARTIAL_EQ;
}

export function CallableOrd<T extends Callable>(): Ord<T> {
	return CALLABLE_ORD;
}

export function CallablePartialOrd<T extends Callable>(): PartialOrd<T> {
	return CALLABLE_PARTIAL_ORD;
}

/** A pointer to a callable trait object hashes its address, then its vtable's. */
export function CallableHash<T extends Callable>(): Hash<T> {
	return CALLABLE_HASH;
}
