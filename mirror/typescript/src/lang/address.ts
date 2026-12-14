/** Where the addresses of objects start, past the null page, and how far apart they are. */
const FIRST_ADDRESS = 0x1000n;
const ADDRESS_STRIDE = 0x10n;

const addresses = new WeakMap<object, bigint>();
let nextAddress = FIRST_ADDRESS;

/** What an object that views another as one of another type keeps it under. */
export const VIEWED: unique symbol = Symbol("rydshift.viewed");

/** `view`, which is the object `origin` as one of another type, and lies where it does. */
export function viewing<View extends object>(view: View, origin: object): View {
	Object.defineProperty(view, VIEWED, { value: origin });
	return view;
}

/** The address of `object`, which is its own for as long as it lives and no other object's. */
export function address(object: object): bigint {
	const known = addresses.get(object);
	if (known !== undefined) return known;
	const origin: unknown = Reflect.get(object, VIEWED);
	if (typeof origin === "object" && origin !== null) return address(origin);
	const given = nextAddress;
	nextAddress += ADDRESS_STRIDE;
	addresses.set(object, given);
	return given;
}

/**
 * The address of `storage`, which stands for `size` bytes: no other object's address falls within
 * them.
 */
export function reserved(storage: object, size: bigint): bigint {
	const known = addresses.get(storage);
	if (known !== undefined) return known;
	const given = nextAddress;
	const spanned = size > ADDRESS_STRIDE ? size : ADDRESS_STRIDE;
	nextAddress += (spanned + ADDRESS_STRIDE - 1n) / ADDRESS_STRIDE * ADDRESS_STRIDE;
	addresses.set(storage, given);
	return given;
}

/** Where the elements each array keeps lie, and the bytes they were given. */
const elements = new WeakMap<object, { readonly address: bigint; readonly spanned: bigint }>();

/**
 * The address of the first element `array` keeps, where its elements are `size` bytes in all: its
 * own, apart from the array's, and another once they outgrow the bytes they were given, as a
 * vector's elements move when it grows.
 */
export function elementsAddress(array: object, size: bigint): bigint {
	const known = elements.get(array);
	if (known !== undefined && size <= known.spanned) return known.address;
	const spanned = size > ADDRESS_STRIDE ? (size + ADDRESS_STRIDE - 1n) / ADDRESS_STRIDE * ADDRESS_STRIDE : ADDRESS_STRIDE;
	const given = { address: nextAddress, spanned };
	nextAddress += spanned;
	elements.set(array, given);
	return given.address;
}

/**
 * Where a place the program holds by value lies, as the address Rust gives it: `offset` bytes
 * into storage the runtime reserves for the variable or allocation the place is a part of.
 */
export class PlaceAddress {
	constructor(
		readonly storage: object,
		readonly offset: bigint,
	) {}

	/** The address Rust compares, orders and hashes a pointer to the place by. */
	get address(): bigint {
		return address(this.storage) + this.offset;
	}
}

/**
 * A value with an address of its own outside the program's objects: one an island keeps, at the
 * island's address of it, with the metadata a pointer to it carries where only that knows its
 * size, which a sized value's has none of.
 */
export abstract class Placed {
	abstract readonly address: bigint;
	abstract readonly extent: bigint | undefined;
}
