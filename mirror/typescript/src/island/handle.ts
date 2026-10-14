import { call, type Island } from "./island.ts";
import { readU32, type Wire, writeU32 } from "./wire.ts";

/**
 * A value that stays in an island, held by the address the island gave for it. The program
 * holds the value as it holds any other; the island drops it when the program lets go.
 */
export class Handle {
	constructor(public address: number) {}
}

/** A value that stays in the island, which crosses as the address it is held by. */
export const handle: Wire<Handle> = {
	encode(writer, value) {
		writeU32(writer, value.address);
	},
	decode: (reader) => new Handle(readU32(reader)),
};

/**
 * Drops the value `held` holds, through the export `name` of the island: the program has let
 * go of it. A destructor that panics in the island panics here.
 */
export function release(island: Island, name: string, held: Handle): undefined {
	call(island, name, held.address);
}
