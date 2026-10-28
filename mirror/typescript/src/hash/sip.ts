import { Hasher } from "./hash.ts";

const MASK_64 = (1n << 64n) - 1n;

function rotateLeft(value: bigint, bits: bigint): bigint {
	return ((value << bits) | (value >> (64n - bits))) & MASK_64;
}

/** SipHash's four words of state. */
interface State {
	v0: bigint;
	v1: bigint;
	v2: bigint;
	v3: bigint;
}

/** One round of SipHash. */
function round(state: State): undefined {
	state.v0 = (state.v0 + state.v1) & MASK_64;
	state.v2 = (state.v2 + state.v3) & MASK_64;
	state.v1 = rotateLeft(state.v1, 13n) ^ state.v0;
	state.v3 = rotateLeft(state.v3, 16n) ^ state.v2;
	state.v0 = rotateLeft(state.v0, 32n);
	state.v2 = (state.v2 + state.v1) & MASK_64;
	state.v0 = (state.v0 + state.v3) & MASK_64;
	state.v1 = rotateLeft(state.v1, 17n) ^ state.v2;
	state.v3 = rotateLeft(state.v3, 21n) ^ state.v0;
	state.v2 = rotateLeft(state.v2, 32n);
	return undefined;
}

/**
 * `std::hash::DefaultHasher`: SipHash-1-3 with both keys zero, as `DefaultHasher::new` makes it,
 * which takes its message as one stream of bytes however it is cut into writes.
 */
export class DefaultHasher extends Hasher {
	state: State = {
		v0: 0x736f6d6570736575n,
		v1: 0x646f72616e646f6dn,
		v2: 0x6c7967656e657261n,
		v3: 0x7465646279746573n,
	};
	/** How many bytes it has taken. */
	length = 0;
	/** The bytes of the word it has not compressed yet, the first lowest. */
	tail = 0n;
	waiting = 0;

	write(bytes: readonly number[]): undefined {
		for (const byte of bytes) {
			this.tail |= BigInt(byte & 0xff) << BigInt(this.waiting * 8);
			this.waiting += 1;
			this.length += 1;
			if (this.waiting === 8) {
				this.state.v3 ^= this.tail;
				round(this.state);
				this.state.v0 ^= this.tail;
				this.tail = 0n;
				this.waiting = 0;
			}
		}
		return undefined;
	}

	finish(): bigint {
		const state = { ...this.state };
		const last = (BigInt(this.length & 0xff) << 56n) | this.tail;
		state.v3 ^= last;
		round(state);
		state.v0 ^= last;
		state.v2 ^= 0xffn;
		round(state);
		round(state);
		round(state);
		return state.v0 ^ state.v1 ^ state.v2 ^ state.v3;
	}
}

export function newDefaultHasher(): DefaultHasher {
	return new DefaultHasher();
}

/** SipHash-1-3 keyed with `k0` and `k1`, as a `RandomState` makes its hashers. */
export function keyedDefaultHasher(k0: bigint, k1: bigint): DefaultHasher {
	const hasher = new DefaultHasher();
	hasher.state.v0 ^= k0;
	hasher.state.v1 ^= k1;
	hasher.state.v2 ^= k0;
	hasher.state.v3 ^= k1;
	return hasher;
}

/** A hasher that has taken what `source` has, which goes on without it. */
export function cloneDefaultHasher(source: DefaultHasher): DefaultHasher {
	const copy = new DefaultHasher();
	copy.state = { ...source.state };
	copy.length = source.length;
	copy.tail = source.tail;
	copy.waiting = source.waiting;
	return copy;
}

export const DefaultDefaultHasher = { default: newDefaultHasher };

export const CloneDefaultHasher = { clone: cloneDefaultHasher };
