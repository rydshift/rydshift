import type { Slice } from "../vec/indexing.ts";

/**
 * A hasher. What a hasher overrides of Rust's `Hasher` is a method of its class, and each other
 * method writes as Rust's default does: a signed integer as the unsigned one of its width, an
 * unsigned one as its bytes in little-endian order, text as its bytes and `0xff`, a length as a
 * `usize`. So a hasher sees the calls Rust's would see.
 */
export abstract class Hasher {
	abstract write(bytes: Slice<number>): undefined;
	abstract finish(): bigint;

	writeU8(value: number): undefined {
		return this.write([value & 0xff]);
	}

	writeU16(value: number): undefined {
		return this.write(littleEndian(BigInt(value), 2));
	}

	writeU32(value: number): undefined {
		return this.write(littleEndian(BigInt(value), 4));
	}

	writeU64(value: bigint): undefined {
		return this.write(littleEndian(value, 8));
	}

	writeU128(value: bigint): undefined {
		return this.write(littleEndian(value, 16));
	}

	/** A `usize` as the program holds it: a number, or a bigint for a build of bigint `usize`. */
	writeUsize(value: number | bigint): undefined {
		return this.usizeBits(BigInt.asUintN(64, BigInt(value)));
	}

	writeI8(value: number): undefined {
		return this.writeU8(value & 0xff);
	}

	writeI16(value: number): undefined {
		return this.writeU16(value & 0xffff);
	}

	writeI32(value: number): undefined {
		return this.writeU32(value >>> 0);
	}

	writeI64(value: bigint): undefined {
		return this.writeU64(BigInt.asUintN(64, value));
	}

	writeI128(value: bigint): undefined {
		return this.writeU128(BigInt.asUintN(128, value));
	}

	/** `write_usize(value as usize)`, whose bits a number may not hold: they are written from the bigint. */
	writeIsize(value: number | bigint): undefined {
		return this.usizeBits(BigInt.asUintN(64, BigInt(value)));
	}

	writeLengthPrefix(length: number): undefined {
		return this.writeUsize(length);
	}

	writeStr(value: string): undefined {
		this.write(Array.from(ENCODER.encode(value)));
		return this.writeU8(0xff);
	}

	/** `write_usize` of the 64 bits `bits`. */
	protected usizeBits(bits: bigint): undefined {
		return this.write(littleEndian(bits, 8));
	}
}

const ENCODER = new TextEncoder();

/** The `count` low bytes of `value`, least significant first. */
export function littleEndian(value: bigint, count: number): number[] {
	const bytes: number[] = [];
	let remaining = BigInt.asUintN(count * 8, value);
	for (let index = 0; index < count; index += 1) {
		bytes.push(Number(remaining & 0xffn));
		remaining >>= 8n;
	}
	return bytes;
}

export function write(self: Hasher, bytes: Slice<number>): undefined { return self.write(bytes); }

export function writeU8(self: Hasher, value: number): undefined { return self.writeU8(value); }

export function writeU16(self: Hasher, value: number): undefined { return self.writeU16(value); }

export function writeU32(self: Hasher, value: number): undefined { return self.writeU32(value); }

export function writeU64(self: Hasher, value: bigint): undefined { return self.writeU64(value); }

export function writeU128(self: Hasher, value: bigint): undefined { return self.writeU128(value); }

export function writeUsize(self: Hasher, value: number | bigint): undefined { return self.writeUsize(value); }

export function writeI8(self: Hasher, value: number): undefined { return self.writeI8(value); }

export function writeI16(self: Hasher, value: number): undefined { return self.writeI16(value); }

export function writeI32(self: Hasher, value: number): undefined { return self.writeI32(value); }

export function writeI64(self: Hasher, value: bigint): undefined { return self.writeI64(value); }

export function writeI128(self: Hasher, value: bigint): undefined { return self.writeI128(value); }

export function writeIsize(self: Hasher, value: number | bigint): undefined { return self.writeIsize(value); }

export function writeLengthPrefix(self: Hasher, length: number): undefined { return self.writeLengthPrefix(length); }

export function writeStr(self: Hasher, value: string): undefined { return self.writeStr(value); }

export function finish(self: Hasher): bigint { return self.finish(); }
