// The codec of a value the runtime's own code made, of a type the program names only by a type
// parameter: what the standard library's own folds hand an impl's own `fold`. Code generic over
// such a type can only hold it, drop it or send it on, so a copy on another side holds its place,
// and one sent back to the side that made it is that value again.

import { of, type Reader, readU32, text, type Wire, type Writer, writeU32 } from "./wire.ts";
import { codecOf, type MessageCodec } from "./messages.ts";
import { identityOf } from "../slice/sort/compose.ts";
import type { SortLayout } from "../slice/sort/layout.ts";

/** This side of a worker's messages, which no other side shares. */
const SIDE = crypto.randomUUID();

/** Each value this side sent as a handle, by its number. */
const sent = new Map<number, unknown>();
let last = 0;

/** What holds the place of a value another side sent as a handle. */
class Handle {
	constructor(
		readonly side: string,
		readonly id: number,
	) {}
}

const handled: Wire<unknown> = of<unknown>({
	encode(writer: Writer, value: unknown) {
		if (value instanceof Handle) {
			text.encode(writer, value.side);
			writeU32(writer, value.id);
			return;
		}
		last += 1;
		sent.set(last, value);
		text.encode(writer, SIDE);
		writeU32(writer, last);
	},
	decode(reader: Reader) {
		const side = text.decode(reader);
		const id = readU32(reader);
		if (side !== SIDE) return new Handle(side, id);
		const value = sent.get(id);
		sent.delete(id);
		return value;
	},
});

/** The codec of any value the runtime's own code made, as a handle to it. */
export const HANDLED: MessageCodec<unknown> = codecOf(handled, undefined, undefined, undefined, undefined, undefined);

/**
 * The codec at `index` of those a call of `fold` or `try_fold` handed an impl's own: what a call of
 * the program's hands, or the handle a call of the runtime's own leaves it to.
 */
export function foldCodec(codecs: unknown, index: number): unknown {
	return Array.isArray(codecs) && codecs[index] !== undefined ? codecs[index] : HANDLED;
}

/** An entry of the program's table of codecs: the template, its atoms' identities, and the instance's codec. */
export type TabledCodecEntry = readonly [string, readonly string[], MessageCodec<unknown>];

const tabledCodecs = new Map<string, MessageCodec<unknown>>();

/** Adds the codec of each instance generic code looks one up of, which the program's build, and that of each package it imports, tabulates. */
export function setTabledCodecs(entries: readonly TabledCodecEntry[]): undefined {
	for (const [template, atoms, codec] of entries) tabledCodecs.set(`${template}:${atoms.join(",")}`, codec);
}

/**
 * The codec of an instance of a type built of an impl's parameters and its method's own, which no
 * one site hands whole: the program's table's, of the type as its item writes it, `template`, and
 * of the identities of the layouts of what it is built of.
 */
export function tabledCodec(template: string, atoms: readonly SortLayout[]): MessageCodec<unknown> {
	const codec = tabledCodecs.get(`${template}:${atoms.map(identityOf).join(",")}`);
	if (codec === undefined) throw new Error("rydshift: an instance of a type whose codec the program's build did not tabulate");
	return codec;
}
