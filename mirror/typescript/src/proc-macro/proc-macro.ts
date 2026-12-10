// `proc_macro` as a translated program reaches it: never from inside a procedural macro, so never
// with the compiler's bridge connected. A stream is only ever the empty one, and every constructor
// of a span or a token asks the bridge and panics as its absence makes it.

import { DebugChar } from "../char/char.ts";
import { display } from "../fmt/text.ts";
import { map } from "../iter/adapters.ts";
import { forEach } from "../iter/consumers.ts";
import type { ArrayIter } from "../iter/iter.ts";
import { empty, from } from "../iter/sources.ts";
import { FORMATTED, panic } from "../lang/panic.ts";
import { stdAt, type StdSite } from "../lang/std-site.ts";
import {
	PROC_MACRO_BRIDGE,
	PROC_MACRO_EXTEND_STREAMS_FOR_EACH,
	PROC_MACRO_EXTEND_STREAMS_SIZE_HINT,
	PROC_MACRO_EXTEND_TREES_FOR_EACH,
	PROC_MACRO_EXTEND_TREES_SIZE_HINT,
	PROC_MACRO_FROM_STREAMS_FOR_EACH,
	PROC_MACRO_FROM_STREAMS_SIZE_HINT,
	PROC_MACRO_FROM_TREES_FOR_EACH,
	PROC_MACRO_FROM_TREES_SIZE_HINT,
	PROC_MACRO_LITERAL_F32_SUFFIXED,
	PROC_MACRO_LITERAL_F32_UNSUFFIXED,
	PROC_MACRO_LITERAL_F64_SUFFIXED,
	PROC_MACRO_LITERAL_F64_UNSUFFIXED,
	PROC_MACRO_PUNCT_NEW,
} from "../lang/std-locations.ts";
import { err, type Result } from "../result/result.ts";
import { madeBuffer } from "../vec/capacity.ts";

const TOKEN_STREAM_BRAND: unique symbol = Symbol("rydshift.tokenStream");
const EXPAND_ERROR_BRAND: unique symbol = Symbol("rydshift.expandError");

/** `proc_macro::TokenStream`: the empty stream, the only one a program with no bridge has. */
export class TokenStream {
	readonly [TOKEN_STREAM_BRAND] = true;
}

/** `proc_macro::ExpandError`, what `expand_expr` of an empty stream gives. */
export class ExpandError {
	readonly [EXPAND_ERROR_BRAND] = true;
}

const EMPTY = new TokenStream();
Object.freeze(EMPTY);

/** The bridge's own tree and stream handle, which a stream's `FromIterator` and `Extend` make
 * room for as many of as the iterator's hint says before taking any. */
const TREE = { size: 20, align: 4 };
const STREAM_HANDLE = { size: 4, align: 4 };

/** `is_available`: whether the program runs inside a procedural macro, which it never does. */
export const isAvailable = (): boolean => false;

/** A function that asks the bridge, its operands evaluated: `Bridge::with`'s `expect` of none. */
export function bridge(..._operands: unknown[]): never {
	return panic("procedural macro API is used outside of a procedural macro", FORMATTED, "report", stdAt(PROC_MACRO_BRIDGE));
}

const PUNCTUATION = ["=", "<", ">", "!", "~", "+", "-", "*", "/", "%", "^", "&", "|", "@", ".", ",", ";", ":", "#", "$", "?", "'"];

/** `Punct::new`: a character no punctuation is refused, then the bridge asked. */
export function punctNew(character: string, _spacing: string): never {
	if (!PUNCTUATION.includes(character)) {
		panic(`unsupported character \`${display(character, DebugChar.fmt)}\``, FORMATTED, "report", stdAt(PROC_MACRO_PUNCT_NEW));
	}
	return bridge();
}

/** A float literal's constructor: a value that is not finite refused, as `Display` writes it,
 * then the bridge asked. */
function floatLiteral(value: number, site: StdSite): never {
	if (!Number.isFinite(value)) {
		const written = Number.isNaN(value) ? "NaN" : value > 0 ? "inf" : "-inf";
		panic(`Invalid float literal ${written}`, FORMATTED, "report", stdAt(site));
	}
	return bridge();
}

export const f32Unsuffixed = (value: number): never => floatLiteral(value, PROC_MACRO_LITERAL_F32_UNSUFFIXED);
export const f32Suffixed = (value: number): never => floatLiteral(value, PROC_MACRO_LITERAL_F32_SUFFIXED);
export const f64Unsuffixed = (value: number): never => floatLiteral(value, PROC_MACRO_LITERAL_F64_UNSUFFIXED);
export const f64Suffixed = (value: number): never => floatLiteral(value, PROC_MACRO_LITERAL_F64_SUFFIXED);

/** `TokenStream::new`. */
export const newStream = (): TokenStream => EMPTY;

/** `is_empty`: always, as no stream holds a tree. */
export const isEmpty = (_stream: TokenStream): boolean => true;

/** `expand_expr`: an empty stream has nothing to expand. */
export const expandExpr = (_stream: TokenStream): Result<TokenStream, ExpandError> => err(new ExpandError());

/** `into_iter`: the trees of the stream, of which there are none. */
export const intoIter = (_stream: TokenStream): ArrayIter<never> => empty<never>();

/** What the helpers behind `FromIterator` and `Extend` do with what they are handed: make it an iterator,
 * make room for its hint's lower bound of `held`, then take each item, of which no tree and no stream holds
 * anything. */
function taken<T>(iterable: Iterable<T>, held: { size: number; align: number }, hinted: StdSite, visited: StdSite): undefined {
	const items = from(iterable);
	madeBuffer(held, items.sizeHint(stdAt(hinted))[0]);
	return forEach(items, () => undefined, stdAt(visited));
}

/** `FromIterator<TokenTree>`. No tree exists, so nothing reads what the iterator is said to yield. */
export function fromTrees(trees: Iterable<unknown>): TokenStream {
	taken(trees, TREE, PROC_MACRO_FROM_TREES_SIZE_HINT, PROC_MACRO_FROM_TREES_FOR_EACH);
	return EMPTY;
}

/** `FromIterator<TokenStream>`. */
export function fromStreams(streams: Iterable<TokenStream>): TokenStream {
	taken(streams, STREAM_HANDLE, PROC_MACRO_FROM_STREAMS_SIZE_HINT, PROC_MACRO_FROM_STREAMS_FOR_EACH);
	return EMPTY;
}

/** `Extend<TokenTree>`. */
export function extendTrees(_stream: unknown, trees: Iterable<unknown>): undefined {
	return taken(trees, TREE, PROC_MACRO_EXTEND_TREES_SIZE_HINT, PROC_MACRO_EXTEND_TREES_FOR_EACH);
}

/** `Extend<TokenStream>`. */
export function extendStreams(_stream: unknown, streams: Iterable<TokenStream>): undefined {
	return taken(streams, STREAM_HANDLE, PROC_MACRO_EXTEND_STREAMS_SIZE_HINT, PROC_MACRO_EXTEND_STREAMS_FOR_EACH);
}

/** `Extend` of a group, a literal, a punctuation or an identifier: the items mapped to trees. */
export function extendItems(stream: unknown, items: Iterable<unknown>): undefined {
	return extendTrees(stream, map(from(items), (item: unknown): unknown => item));
}
