import { Hasher } from "./hash.ts";

const MASK_64 = (1n << 64n) - 1n;
const OFFSET = 0xcbf29ce484222325n;
const PRIME = 0x100000001b3n;

/**
 * The hasher a hash map buckets its keys by. Nothing a program sees depends on it, since a map
 * iterates in the order of insertion, so it is the cheapest that spreads keys: FNV-1a.
 */
export class KeyHasher extends Hasher {
	state = OFFSET;

	write(bytes: readonly number[]): undefined {
		for (const byte of bytes) {
			this.state ^= BigInt(byte & 0xff);
			this.state = (this.state * PRIME) & MASK_64;
		}
		return undefined;
	}

	finish(): bigint {
		return this.state;
	}
}
