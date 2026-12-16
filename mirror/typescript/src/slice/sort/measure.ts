// How generic code measures a value of an unsized type it is handed that ends in a trait object,
// a slice or text inside structs: what the value holds there, laid after the part of each type
// around it before it, as `size_of_val` lays it.

import { textLength } from "../../str/utf8.ts";
import { SliceMut } from "../../vec/slice-mut.ts";
import { enclosingLayout, type LayoutSize, type RustLayout, unsizedLayout } from "./rust-layout.ts";

/** How a value reaches its unsized part: a field by its key or position, or as itself. */
export type TailStep = string | number | null;

/** The unsized part: a trait object, text, bytes, or a slice of elements of a layout. */
export type UnsizedTail = "object" | "text" | "bytes" | RustLayout;

/** What lies before the unsized part in a type around it: where it starts, the type's alignment without it, and what a `repr(packed)` caps its alignment at, 0 where nothing does. */
export type TailPrefix = readonly [offset: LayoutSize, align: number, packed: number];

/** The measure of a value whose unsized part `steps` reach, laid after each of `prefixes`, outermost first. */
export function measuring(
	steps: readonly TailStep[],
	prefixes: readonly TailPrefix[],
	tail: UnsizedTail,
): (value: unknown) => RustLayout {
	return (value) => {
		let held = value;
		for (const step of steps) held = step === null ? held : stepped(held, step);
		let laid = tailLayout(held, tail);
		for (const [offset, align, packed] of [...prefixes].reverse()) {
			laid = enclosingLayout(laid, offset, align, packed);
		}
		return laid;
	};
}

function stepped(held: unknown, step: string | number): unknown {
	if (typeof held !== "object" || held === null) {
		throw new Error("rydshift: a measured value without the part its type holds");
	}
	const part: unknown = Reflect.get(held, step);
	return part;
}

function tailLayout(held: unknown, tail: UnsizedTail): RustLayout {
	if (tail === "text") {
		if (typeof held !== "string") throw new Error("rydshift: measured text that is not text");
		return { size: textLength(held), align: 1 };
	}
	if (tail === "bytes" || typeof tail === "object") {
		const count = Array.isArray(held) || held instanceof SliceMut ? held.length : undefined;
		if (count === undefined) throw new Error("rydshift: a measured slice that is not one");
		return tail === "bytes" ? { size: count, align: 1 } : unsizedLayout(tail, count);
	}
	if (typeof held === "object" && held !== null && "layout" in held) {
		const layout: unknown = held.layout;
		if (typeof layout === "object" && layout !== null && "size" in layout && "align" in layout) {
			const { size, align } = layout;
			if ((typeof size === "number" || typeof size === "bigint") && typeof align === "number") return { size, align };
		}
	}
	throw new Error("rydshift: a measured trait object without the layout it was made of");
}
