export * as Result from "./namespaces/result.ts";
export type Result<T, E> = { readonly ok: true; readonly value: T } | { readonly ok: false; readonly error: E };

export { err, ok } from "./result.ts";
