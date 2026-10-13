import type { Some } from "./option.ts";

export * as Option from "./namespaces/option.ts";
export type Option<T> =
	| (T extends null | undefined | Some<unknown> ? Some<T> : T)
	| null;

export { copySome, Some, some, unwrapSome } from "./option.ts";
