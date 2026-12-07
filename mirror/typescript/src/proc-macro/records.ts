// The records of `proc_macro`'s impls: the empty stream's, the error of expanding it, and those of
// the types of which no value exists, whose every member takes one and so is never called.

import { debugList, finishDebugList } from "../fmt/builders.ts";
import { type FmtResult, failed, OK_UNIT, writeStrFormatter } from "../fmt/fmt.ts";
import type { Clone, Debug, Default, Display, FromStr, PartialEq } from "../lang/traits.ts";
import { bridge, type ExpandError, newStream, type TokenStream } from "./proc-macro.ts";
import { errorRecord } from "../lang/dyn.ts";

/** A member of an impl for a type of which no value exists. */
const absurd = (value: never): never => value;

export const UnmadeClone: Clone<never> = { clone: absurd };
export const UnmadeDebug: Debug<never> = { fmt: absurd };
export const UnmadeDisplay: Display<never> = { fmt: absurd };
export const UnmadePartialEq: PartialEq<never, never> = { eq: absurd };
export const UnmadeError = errorRecord(absurd);

/** `FromStr` of a stream and of a literal, which asks the bridge to lex. */
export const FromStrBridged: FromStr<never, never> = { fromStr: (text) => bridge(text) };

export const CloneTokenStream: Clone<TokenStream> = { clone: (stream) => stream };
export const DefaultTokenStream: Default<TokenStream> = { default: newStream };

/** `TokenStream ` and the list of its trees, which is empty. */
export const DebugTokenStream: Debug<TokenStream> = {
	fmt: (_stream, formatter): FmtResult => {
		const named = writeStrFormatter(formatter, "TokenStream ");
		return failed(named) ? named : finishDebugList(debugList(formatter));
	},
};

/** The text of no tokens, which writes nothing, padded or not. */
export const DisplayTokenStream: Display<TokenStream> = { fmt: () => OK_UNIT };

export const DebugExpandError: Debug<ExpandError> = { fmt: (_error, formatter) => writeStrFormatter(formatter, "ExpandError") };
export const DisplayExpandError: Display<ExpandError> = {
	fmt: (_error, formatter) => writeStrFormatter(formatter, "macro expansion failed"),
};
export const ErrorExpandError = errorRecord((_error: ExpandError): null => null);
