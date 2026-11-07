import type { AtomicCell as AtomicCellObject, AtomicOrdering as AtomicOrderingType } from "./atomic.ts";

export * as Atomic from "./namespaces/atomic.ts";
export type Atomic<T extends number | bigint | boolean> = AtomicCellObject<T>;
export * as AtomicOrdering from "./namespaces/ordering.ts";
export type AtomicOrdering = AtomicOrderingType;
