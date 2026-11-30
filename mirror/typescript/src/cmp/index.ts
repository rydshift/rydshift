import type { Reverse as ReverseObject } from "./cmp.ts";

export * as Ordering from "./namespaces/ordering.ts";
export * as Reverse from "./namespaces/reverse.ts";
export type ReverseType<T> = ReverseObject<T>;
export * as Cmp from "./namespaces/cmp.ts";
export type { Ordering as OrderingType } from "./cmp.ts";
