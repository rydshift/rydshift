import type { BinaryHeap as BinaryHeapObject, PeekMut as PeekMutObject } from "./binary-heap.ts";

export * as BinaryHeap from "./namespaces/binary-heap.ts";
export type BinaryHeapType<T> = BinaryHeapObject<T>;
export * as PeekMut from "./namespaces/peek-mut.ts";
export type PeekMutType<T> = PeekMutObject<T>;
