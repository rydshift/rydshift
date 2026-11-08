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
