const MASK_64 = (1n << 64n) - 1n;
const OFFSET = 0xcbf29ce484222325n;
const PRIME = 0x100000001b3n;

export class Hasher {
	state = OFFSET;
}

export function writeByte(self: Hasher, value: number): undefined {
	self.state ^= BigInt(value & 0xff);
	self.state = (self.state * PRIME) & MASK_64;
}

export function writeBig(self: Hasher, value: bigint, bytes: number): undefined {
	let remaining = BigInt.asUintN(bytes * 8, value);
	for (let index = 0; index < bytes; index += 1) {
		writeByte(self, Number(remaining & 0xffn));
		remaining >>= 8n;
	}
}

export function writeU8(self: Hasher, value: number): undefined { writeBig(self, BigInt(value), 1); return undefined; }

export function writeU16(self: Hasher, value: number): undefined { writeBig(self, BigInt(value), 2); return undefined; }

export function writeU32(self: Hasher, value: number): undefined { writeBig(self, BigInt(value), 4); return undefined; }

export function writeU64(self: Hasher, value: bigint): undefined { writeBig(self, value, 8); return undefined; }

export function writeU128(self: Hasher, value: bigint): undefined { writeBig(self, value, 16); return undefined; }

export function writeUsize(self: Hasher, value: number): undefined { writeBig(self, BigInt(value), 8); return undefined; }

export function writeI8(self: Hasher, value: number): undefined { writeBig(self, BigInt(value), 1); return undefined; }

export function writeI16(self: Hasher, value: number): undefined { writeBig(self, BigInt(value), 2); return undefined; }

export function writeI32(self: Hasher, value: number): undefined { writeBig(self, BigInt(value), 4); return undefined; }

export function writeI64(self: Hasher, value: bigint): undefined { writeBig(self, value, 8); return undefined; }

export function writeI128(self: Hasher, value: bigint): undefined { writeBig(self, value, 16); return undefined; }

export function writeIsize(self: Hasher, value: number): undefined { writeBig(self, BigInt(value), 8); return undefined; }

export function writeStr(self: Hasher, value: string): undefined {
	for (const byte of new TextEncoder().encode(value)) writeByte(self, byte);
	writeByte(self, 0xff);
	return undefined;
}

export function finish(self: Hasher): bigint { return self.state; }

export const DefaultHasher = Hasher;
