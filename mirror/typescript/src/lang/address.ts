/** Where the addresses of objects start, past the null page, and how far apart they are. */
const FIRST_ADDRESS = 0x1000n;
const ADDRESS_STRIDE = 0x10n;

const addresses = new WeakMap<object, bigint>();
let nextAddress = FIRST_ADDRESS;

/** The address of `object`, which is its own for as long as it lives and no other object's. */
export function address(object: object): bigint {
	const known = addresses.get(object);
	if (known !== undefined) return known;
	const given = nextAddress;
	nextAddress += ADDRESS_STRIDE;
	addresses.set(object, given);
	return given;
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
