import { exactSize, type RustLayout } from "./rust-layout.ts";
import type { DiscriminantReader } from "../../mem/discriminant/discriminant.ts";

/**
 * What Rust's sorts read of the element type, which decides how they compare: its size in
 * bytes, whether it is `Copy`, and whether it is `Freeze` (holds no interior mutability
 * outside a pointer); whether it has no drop glue, which `mem::needs_drop` reads; its name, as rustc writes it, which `PhantomData`'s `Debug` writes; the
 * identity rustc's `TypeId` holds of it, which `Any` gives, null of a composed type no generic
 * code reads the identity of; and what composing a type built of it reads (`rust-layout.ts`).
 * The compiler writes it from the type's layout in the program.
 */
export interface SortLayout extends RustLayout {
  readonly copy: boolean;
  readonly freeze: boolean;
  readonly dropFree: boolean;
  readonly name: string;
  readonly identity: string | null;
  readonly discriminant?: DiscriminantReader;
  /** The layout of a value of the type, unsized, which lies partly in what the value holds. */
  readonly measure?: (value: unknown) => RustLayout;
}

/** `SMALL_SORT_GENERAL_SCRATCH_LEN`: what the general small sort needs beside the slice. */
export const SMALL_SORT_GENERAL_SCRATCH_LENGTH = 48;

/** Below this many elements every sort is an insertion sort. */
export const ALWAYS_INSERTION_SORT_LENGTH = 20;

const SMALL_SORT_FALLBACK_THRESHOLD = 16;
const SMALL_SORT_GENERAL_THRESHOLD = 32;
const SMALL_SORT_NETWORK_THRESHOLD = 32;
const SMALL_SORT_NETWORK_SCRATCH_LENGTH = 32;
const MAX_STACK_ARRAY_SIZE = 4096;
const MAX_BRANCHLESS_PARTITION_SIZE = 96;

/** How a sort finishes a short run: the small sort it calls, and the longest run it is for. */
export interface SmallSort {
  readonly kind: "insertion" | "general" | "network";
  readonly threshold: number;
}

const INSERTION: SmallSort = { kind: "insertion", threshold: SMALL_SORT_FALLBACK_THRESHOLD };
const GENERAL: SmallSort = { kind: "general", threshold: SMALL_SORT_GENERAL_THRESHOLD };
const NETWORK: SmallSort = { kind: "network", threshold: SMALL_SORT_NETWORK_THRESHOLD };

/** `StableSmallSortTypeImpl`: the general small sort for a `Freeze` type. */
export function stableSmallSort(layout: SortLayout): SmallSort {
  return layout.freeze ? GENERAL : INSERTION;
}

/** `UnstableSmallSortTypeImpl`, which also asks whether the type is `Copy` and how large. */
export function unstableSmallSort(layout: SortLayout): SmallSort {
  if (!layout.freeze) return INSERTION;
  if (
    layout.copy && exactSize(layout.size) <= 8n &&
    exactSize(layout.size) * BigInt(SMALL_SORT_NETWORK_SCRATCH_LENGTH) <= BigInt(MAX_STACK_ARRAY_SIZE)
  ) return NETWORK;
  if (exactSize(layout.size) * BigInt(SMALL_SORT_GENERAL_SCRATCH_LENGTH) <= BigInt(MAX_STACK_ARRAY_SIZE)) return GENERAL;
  return INSERTION;
}

/** Whether the unstable partition is the branchless Lomuto one, as for types up to 96 bytes. */
export function partitionsBranchless(layout: SortLayout): boolean {
  return exactSize(layout.size) <= BigInt(MAX_BRANCHLESS_PARTITION_SIZE);
}
