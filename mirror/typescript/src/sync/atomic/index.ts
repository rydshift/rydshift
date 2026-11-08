import type { AtomicCell as AtomicCellObject, AtomicOrdering as AtomicOrderingType } from "./atomic.ts";

export * as Atomic from "./namespaces/atomic.ts";
export type Atomic<T> = AtomicCellObject<T>;
export * as AtomicOrdering from "./namespaces/ordering.ts";
export type AtomicOrdering = AtomicOrderingType;
