import type { ExpandError as ExpandErrorObject, TokenStream as TokenStreamObject } from "./proc-macro.ts";
export * as ProcMacro from "./namespaces/proc-macro.ts";
export * as TokenStream from "./namespaces/token-stream.ts";
export type TokenStreamType = TokenStreamObject;
export * as ExpandError from "./namespaces/expand-error.ts";
export type ExpandErrorType = ExpandErrorObject;
