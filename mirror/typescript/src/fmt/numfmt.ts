// `core::num::fmt`: a number as `Formatter::pad_formatted_parts` writes it, its sign and its
// parts, each written by its own `write_str`.

/** A part: text written as it is (`Copy`, or `Num`'s digits), or a run of zeros (`Zero`). */
export type Part = string | { readonly zeros: number };

/** `numfmt::Formatted`: the sign, then the parts. */
export interface Formatted {
	readonly sign: string;
	readonly parts: readonly Part[];
}

/** What `formatted` writes, in characters, all of them ASCII. */
export function formattedLength(formatted: Formatted): number {
	return formatted.parts.reduce((length, part) => length + (typeof part === "string" ? part.length : part.zeros), formatted.sign.length);
}
