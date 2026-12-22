import { Placed } from "../lang/address.ts";
import { call, collected, type Island } from "./island.ts";
import { readU64, type Wire, writeU64 } from "./wire.ts";

/**
 * A value that stays in an island, held by the address the island gave for it, which is as wide
 * as the island's pointers. The program holds the value as it holds any other; the island drops
 * it when the program lets go.
 */
export class Handle extends Placed {
	constructor(public address: bigint) {
		super();
	}

	get extent(): undefined {
		return undefined;
	}
}

/** A value that stays in the island, which crosses as the address it is held by. */
export const handle: Wire<Handle> = {
	encode(writer, value) {
		writer.parts += 1;
		writeU64(writer, value.address);
	},
	decode(reader) {
		reader.parts += 1;
		return new Handle(readU64(reader));
	},
};

/**
 * A value that stays in an island whose size only a pointer to it knows, held by its address and
 * that pointer's metadata, each as wide as the island's pointers: the length of the slice or text
 * the value ends in, or the vtable of the trait object it ends in.
 */
export class WideHandle extends Placed {
	constructor(
		public address: bigint,
		public extent: bigint,
	) {
		super();
	}
}

/** A value that stays in the island whose size only a pointer knows, which crosses as its address and metadata. */
export const wideHandle: Wire<WideHandle> = {
	encode(writer, value) {
		writer.parts += 1;
		writeU64(writer, value.address);
		writeU64(writer, value.extent);
	},
	decode(reader) {
		reader.parts += 1;
		return new WideHandle(readU64(reader), readU64(reader));
	},
	extent(value) {
		return value.extent;
	},
};

/**
 * A slice of values that stay in an island, lent where its elements are and how many there are,
 * each as wide as the island's pointers. The program holds it as it holds a reference; nothing
 * of it is the program's to drop.
 */
export class HandleElements {
	constructor(
		public start: bigint,
		public length: bigint,
	) {}
}

/** A slice of values that stay in the island, which crosses as where its elements are and how many. */
export const handleElements: Wire<HandleElements> = {
	encode(writer, value) {
		writeU64(writer, value.start);
		writeU64(writer, value.length);
	},
	decode: (reader) => new HandleElements(readU64(reader), readU64(reader)),
};

/** A value of a `Copy` type, released through the export `release` of `island`. */
interface Unreached {
	readonly island: Island;
	readonly release: string;
	readonly address: bigint;
}

/**
 * Frees each value of a `Copy` type the program no longer reaches. Such a value has no
 * destructor, so when the island frees it is nothing the program can see.
 */
const unreached = new FinalizationRegistry<Unreached>(({ island, release, address }) => {
	collected(island, release, address);
});

/** The value of a `Copy` type at `address`, which the program holds until it no longer reaches it. */
function held(island: Island, release: string, address: bigint): Handle {
	const made = new Handle(address);
	unreached.register(made, { island, release, address });
	return made;
}

/**
 * Values of a `Copy` type that stay in `island`: each one read is the program's until it no
 * longer reaches it, and then released through the export `release`.
 */
export function copiedHandle(island: Island, release: string): Wire<Handle> {
	return {
		encode: handle.encode,
		decode: (reader) => held(island, release, readU64(reader)),
	};
}

/**
 * A copy of `value`, of a `Copy` type that stays in `island`: a value of its own, made by the
 * export `copy`, which the program holds as `copiedHandle` reads one.
 */
export function copyHandle(island: Island, copy: string, release: string, value: Handle): Handle {
	const address = call(island, copy, value.address);
	if (typeof address !== "bigint") {
		throw new Error(`the island's copy \`${copy}\` gave no address`);
	}
	return held(island, release, address);
}

/**
 * Drops the value `held` holds, through the export `name` of the island: the program has let
 * go of it. A destructor that panics in the island panics here.
 */
export function release(island: Island, name: string, held: Handle | WideHandle): undefined {
	if (held instanceof WideHandle) call(island, name, held.address, held.extent);
	else call(island, name, held.address);
}
