import type { CaseMapping } from "./case.ts";
import type { CharTryFromError as CharTryFromErrorObject, ParseCharError as ParseCharErrorObject, TryFromCharError as TryFromCharErrorObject } from "./convert.ts";

export * as Char from "./namespaces/char.ts";
export * as ParseCharError from "./namespaces/parse-char-error.ts";
export type ParseCharErrorType = ParseCharErrorObject;
export * as CharTryFromError from "./namespaces/char-try-from-error.ts";
export type CharTryFromErrorType = CharTryFromErrorObject;
export * as TryFromCharError from "./namespaces/try-from-char-error.ts";
export type TryFromCharErrorType = TryFromCharErrorObject;
export * as ToLowercase from "./namespaces/to-lowercase.ts";
export type ToLowercaseType = CaseMapping;
export * as ToUppercase from "./namespaces/to-uppercase.ts";
export type ToUppercaseType = CaseMapping;
