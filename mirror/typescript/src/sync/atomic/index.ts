import type { AtomicCell as AtomicCellObject, AtomicOrdering as AtomicOrderingObject } from "./atomic.ts";

export * as Atomic from "./namespaces/atomic.ts";
export type AtomicType<T> = AtomicCellObject<T>;
export * as AtomicOrdering from "./namespaces/ordering.ts";
export type AtomicOrderingType = AtomicOrderingObject;
