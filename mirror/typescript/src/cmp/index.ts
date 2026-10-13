import type { Reverse as ReverseObject } from "./cmp.ts";

export * as Ordering from "./namespaces/ordering.ts";
export type Ordering = "Less" | "Equal" | "Greater";
export * as Reverse from "./namespaces/reverse.ts";
export type Reverse<T> = ReverseObject<T>;
export * as Cmp from "./namespaces/cmp.ts";
