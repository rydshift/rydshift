// The memory an island compiled for threads imports: every thread's instance shares it, so
// the host makes it, as large as the island asks, before any instance exists.

const HEADER = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
const IMPORT_SECTION = 2;
const FUNCTION = 0;
const TABLE = 1;
const MEMORY = 2;
const GLOBAL = 3;
const TAG = 4;
const HAS_MAXIMUM = 1;
const SHARED = 2;

/** Where the memory an island imports comes from, as the island names it. */
const MEMORY_MODULE = "env";
const MEMORY_NAME = "memory";

/** The size of a memory an island imports, in pages, and whether its threads share it. */
export interface MemoryLimits {
	initial: number;
	maximum: number | undefined;
	shared: boolean;
}

/** Reads a module's bytes from the start, trusting no length they give. */
class Cursor {
	at = 0;

	constructor(readonly bytes: Uint8Array) {}

	byte(): number {
		const value = this.bytes[this.at];
		if (value === undefined) throw new Error("the island's bytes end inside what they started");
		this.at += 1;
		return value;
	}

	/** An unsigned LEB128 number of at most 32 bits. */
	number(): number {
		let value = 0;
		for (let shift = 0; shift < 35; shift += 7) {
			const byte = this.byte();
			value += (byte & 0x7f) * 2 ** shift;
			if ((byte & 0x80) === 0) return value;
		}
		throw new Error("a number in the island's bytes takes more bytes than any number does");
	}

	skip(length: number): undefined {
		if (this.at + length > this.bytes.length) throw new Error("the island's bytes end inside what they started");
		this.at += length;
	}

	name(): string {
		const length = this.number();
		const start = this.at;
		this.skip(length);
		return new TextDecoder("utf-8", { fatal: true }).decode(this.bytes.subarray(start, this.at));
	}

	limits(): MemoryLimits {
		const flags = this.byte();
		const initial = this.number();
		const maximum = (flags & HAS_MAXIMUM) === 0 ? undefined : this.number();
		return { initial, maximum, shared: (flags & SHARED) !== 0 };
	}
}

/** The bytes a buffer source holds, without copying them. */
export function bytesOf(source: BufferSource): Uint8Array {
	return source instanceof ArrayBuffer ? new Uint8Array(source) : new Uint8Array(source.buffer, source.byteOffset, source.byteLength);
}

/** The memory the module in `bytes` imports, when it imports one. */
export function importedMemory(bytes: Uint8Array): MemoryLimits | undefined {
	const cursor = new Cursor(bytes);
	for (const expected of HEADER) {
		if (cursor.byte() !== expected) throw new Error("the island is not a WebAssembly module");
	}
	while (cursor.at < bytes.length) {
		const id = cursor.byte();
		const size = cursor.number();
		if (id !== IMPORT_SECTION) {
			cursor.skip(size);
			continue;
		}
		const count = cursor.number();
		for (let index = 0; index < count; index += 1) {
			const module = cursor.name();
			const name = cursor.name();
			const kind = cursor.byte();
			if (kind === FUNCTION) cursor.number();
			else if (kind === TABLE) {
				cursor.byte();
				cursor.limits();
			} else if (kind === MEMORY) {
				const limits = cursor.limits();
				if (module === MEMORY_MODULE && name === MEMORY_NAME) return limits;
			} else if (kind === GLOBAL) cursor.skip(2);
			else if (kind === TAG) {
				cursor.byte();
				cursor.number();
			} else throw new Error(`the island imports something of kind ${kind}`);
		}
		return undefined;
	}
	return undefined;
}

/**
 * The buffer of `memory`, holding at least `end` bytes. Another thread may have grown a
 * shared memory since this one last asked for its buffer, which then still has the old
 * length: growing it by nothing gives the buffer as large as the memory is.
 */
export function buffer(memory: WebAssembly.Memory, end: number): ArrayBuffer {
	if (memory.buffer.byteLength < end) memory.grow(0);
	return memory.buffer;
}

/**
 * The `length` bytes of `memory` at `offset`, to read: a view of a memory of one thread, and a
 * copy of a shared one, which a page decodes no text from, and which another thread may change
 * under the reader.
 */
export function bytes(memory: WebAssembly.Memory, offset: number, length: number): Uint8Array {
	const view = new Uint8Array(buffer(memory, offset + length), offset, length);
	return typeof SharedArrayBuffer !== "undefined" && view.buffer instanceof SharedArrayBuffer ? view.slice() : view;
}
