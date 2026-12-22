// What the standard library cuts out of text whose address the program reads: the pieces of a
// search, the halves of a split and what trimming ASCII or a prefix and a suffix leave, each the
// `Ref` of where it lies in the text it was cut from.
import { encodeUtf8 } from "../char/char.ts";
import { cloneMap } from "../iter/clone.ts";
import { rowPlace } from "../lang/address.ts";
import { PlacedRef } from "../lang/ref.ts";
import type { Slice } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import { Iter, type MapIter } from "../iter/iter.ts";
import type { Ref } from "../lang/ref.ts";
import type { Clone, Debug } from "../lang/traits.ts";
import type { Integer } from "../num/integer/spec.ts";
import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import { splitAt, splitAtChecked } from "./mutation.ts";
import { stripCircumfix, trimAscii, trimAsciiEnd, trimAsciiStart, trimPrefix, trimSuffix } from "./operations.ts";
import {
	cloneStrMatchIndices,
	cloneStrMatchIndicesWide,
	cloneStrPieces,
	debugStrPieces,
	SplitAsciiWhitespace,
	SplitWhitespace,
	StrLines,
	StrMatches,
	StrSplit,
} from "./pieces.ts";
import { endPiece, piece, type TextSource, textOf } from "./placed.ts";
import type { StrPattern } from "./str.ts";
import { textLength } from "./utf8.ts";

/** An iterator of the pieces of a search of text, which knows where the piece it last gave starts. */
export type TextPieces = StrSplit | SplitWhitespace | StrLines | StrMatches | SplitAsciiWhitespace;

/** The byte the piece `pieces` last gave starts at. */
function startOf(pieces: TextPieces): number {
	if (pieces instanceof StrSplit) return pieces.pieces.started;
	if (pieces instanceof SplitWhitespace || pieces instanceof StrLines) return pieces.split.pieces.started;
	return pieces.started;
}

/** `pieces` as a search of text, which a clone of it is too. */
function asPieces(pieces: Iter<string>): TextPieces {
	if (
		pieces instanceof StrSplit || pieces instanceof SplitWhitespace || pieces instanceof StrLines ||
		pieces instanceof StrMatches || pieces instanceof SplitAsciiWhitespace
	) return pieces;
	throw new Error("rydshift: the pieces of a search of text no search made");
}

/** The pieces `pieces` gives of `source`, each where it lies in it. */
export class PlacedPieces extends Iter<Ref<string>> {
	constructor(readonly source: Ref<string>, readonly pieces: TextPieces) {
		super();
	}

	private placed(given: Option<string>): Option<Ref<string>> {
		return given === null ? null : some(piece(this.source, startOf(this.pieces), unwrapSome(given)));
	}

	next(): Option<Ref<string>> {
		return this.placed(this.pieces.next());
	}

	override nextBack(): Option<Ref<string>> {
		return this.placed(this.pieces.nextBack());
	}

	override drop(): undefined {
		return this.pieces.drop();
	}
}

/** The pieces `make` cuts the text of `source` into, handed `rest` after it, each where it lies. */
export function placedPieces<Rest extends unknown[]>(
	source: TextSource,
	make: (text: string, ...rest: Rest) => TextPieces,
	...rest: Rest
): PlacedPieces {
	const text = textOf(source);
	return new PlacedPieces(text, make(text.v, ...rest));
}

/** The matches `indices` gives of `source`, each with where it starts, where it lies. */
export class PlacedIndices<Index extends number | bigint> extends Iter<[Index, Ref<string>]> {
	constructor(readonly source: Ref<string>, readonly indices: Iter<[Index, string]>) {
		super();
	}

	private placed(given: Option<[Index, string]>): Option<[Index, Ref<string>]> {
		if (given === null) return null;
		const [index, text] = unwrapSome(given);
		return some([index, piece(this.source, Number(index), text)]);
	}

	next(): Option<[Index, Ref<string>]> {
		return this.placed(this.indices.next());
	}

	override nextBack(): Option<[Index, Ref<string>]> {
		return this.placed(this.indices.nextBack());
	}

	override drop(): undefined {
		return this.indices.drop();
	}
}

/** The matches `make` finds in the text of `source`, handed `rest` after it, each where it lies. */
export function placedIndices<Index extends number | bigint, Rest extends unknown[]>(
	source: TextSource,
	make: (text: string, ...rest: Rest) => Iter<[Index, string]>,
	...rest: Rest
): PlacedIndices<Index> {
	const text = textOf(source);
	return new PlacedIndices(text, make(text.v, ...rest));
}

/** Placed pieces and placed matches, written as the search they step. */
export const debugPlacedPieces: Debug<PlacedPieces | PlacedIndices<number> | PlacedIndices<bigint>> = {
	fmt: (placed, formatter) =>
		placed instanceof PlacedPieces ? debugStrPieces.fmt(placed.pieces, formatter) : debugStrPieces.fmt(placed.indices, formatter),
};

/** `Clone` of placed pieces: where they are, of the same text. */
export function clonePlacedPieces(): Clone<PlacedPieces> {
	const pieces = cloneStrPieces();
	return { clone: (placed) => new PlacedPieces(placed.source, asPieces(pieces.clone(placed.pieces))) };
}

/** `Clone` of placed matches, whose offsets are numbers: where they are, of the same text. */
export function clonePlacedIndices(): Clone<PlacedIndices<number>> {
	const indices = cloneStrMatchIndices();
	return { clone: (placed) => new PlacedIndices(placed.source, indices.clone(placed.indices)) };
}

/** `Clone` of placed matches whose offsets are bigints. */
export function clonePlacedIndicesWide(): Clone<PlacedIndices<bigint>> {
	const indices = cloneStrMatchIndicesWide();
	return { clone: (placed) => new PlacedIndices(placed.source, indices.clone(placed.indices)) };
}

/** `Clone` of placed matches whose offsets cross out of the runtime as a mapping of them. */
export function cloneCrossedPlacedIndices<U>(): Clone<MapIter<[number, Ref<string>], U>> {
	return cloneMap(clonePlacedIndices(), { clone: (mapper) => mapper });
}

/** `char::encode_utf8`: the text it writes into `dst`, which lies where the bytes it wrote do. */
export function placedEncodeUtf8(character: string, dst: Slice<number>): Ref<string> {
	const encoded = encodeUtf8(character, dst);
	const [array, start] = dst instanceof SliceMut ? [dst.array, dst.start] : [dst, 0];
	return new PlacedRef(encoded, rowPlace(array, 1n, 1n, BigInt(start)));
}

/** `split_at`: the text before `middle` and the rest, each where it lies, or the panic. */
export function placedSplitAt(source: TextSource, middle: Integer): [Ref<string>, Ref<string>] {
	const text = textOf(source);
	const [before, after] = splitAt(text.v, middle);
	return [piece(text, 0, before), endPiece(text, after)];
}

/** `split_at_checked`. */
export function placedSplitAtChecked(source: TextSource, middle: Integer): Option<[Ref<string>, Ref<string>]> {
	const text = textOf(source);
	const halves = splitAtChecked(text.v, middle);
	if (halves === null) return null;
	const [before, after] = unwrapSome(halves);
	return some([piece(text, 0, before), endPiece(text, after)]);
}

export function placedTrimAscii(source: TextSource): Ref<string> {
	const text = textOf(source);
	return piece(text, textLength(text.v) - textLength(trimAsciiStart(text.v)), trimAscii(text.v));
}

export function placedTrimAsciiStart(source: TextSource): Ref<string> {
	const text = textOf(source);
	return endPiece(text, trimAsciiStart(text.v));
}

export function placedTrimAsciiEnd(source: TextSource): Ref<string> {
	const text = textOf(source);
	return piece(text, 0, trimAsciiEnd(text.v));
}

export function placedTrimPrefix(source: TextSource, prefix: StrPattern): Ref<string> {
	const text = textOf(source);
	return endPiece(text, trimPrefix(text.v, prefix));
}

export function placedTrimSuffix(source: TextSource, suffix: StrPattern): Ref<string> {
	const text = textOf(source);
	return piece(text, 0, trimSuffix(text.v, suffix));
}

/** `strip_circumfix`: what is between the prefix and the suffix, where it lies. */
export function placedStripCircumfix(source: TextSource, prefix: StrPattern, suffix: StrPattern): Option<Ref<string>> {
	const text = textOf(source);
	const stripped = stripCircumfix(text.v, prefix, suffix);
	if (stripped === null) return null;
	const start = textLength(text.v) - textLength(trimPrefix(text.v, prefix));
	return some(piece(text, start, unwrapSome(stripped)));
}
