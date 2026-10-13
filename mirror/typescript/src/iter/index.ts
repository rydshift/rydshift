import type { Iter as IterClass } from "./iter.ts";

export * as Iter from "./namespaces/iter.ts";
export type Iter<T> = IterClass<T>;

export { Peekable } from "./iter.ts";
export type { DoubleEndedIter } from "./iter.ts";
