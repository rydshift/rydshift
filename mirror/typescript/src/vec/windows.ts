// The windows of a slice: its chunks counted from the front or the end, exact or with a short
// last one, and its overlapping windows. Each iterator keeps the slice it windows, so its `Debug`
// writes what is left of it as Rust's does.
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import { type FmtResult, type Formatter, writeStrFormatter } from "../fmt/fmt.ts";
import { lengthPointer } from "../fmt/pointer.ts";
import { ArrayIter } from "../iter/iter.ts";
import type { Location } from "../lang/location.ts";
import { LITERAL, panic } from "../lang/panic.ts";
import type { Debug } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import { sliceAddress } from "../ptr/slices.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { arrayOf, length, type Slice, sliceMut } from "./indexing.ts";
import { Debug as DebugSlice } from "./records.ts";
import type { SliceMut } from "./slice-mut.ts";

/** Rust's type of the windows: how it cuts the slice, and its name. */
export type Windowed = "Chunks" | "ChunksExact" | "RChunks" | "RChunksExact" | "Windows";

/** Each way of cutting a slice into windows, in the order a worker's message names them by. */
export const WINDOWINGS: readonly Windowed[] = ["Chunks", "ChunksExact", "RChunks", "RChunksExact", "Windows"];

/**
 * The windows of `source`, `size` elements each, as `windowed` cuts them. `offset` is how many of
 * them a clone's original had given from the front when it was cloned; `emptied` is whether an
 * `nth` past the end emptied what is left, as Rust's does where `next` leaves it.
 */
export class SliceWindows<T, W> extends ArrayIter<W> {
  constructor(
    windows: readonly W[],
    readonly source: Slice<T>,
    readonly size: number,
    readonly windowed: Windowed,
    readonly offset = 0,
    public emptied = false,
  ) {
    super(windows);
  }

  override remade(values: readonly W[]): ArrayIter<W> {
    return new SliceWindows(values, this.source, this.size, this.windowed, this.offset + this.front, this.emptied);
  }

  override nth(index: number, dropItem?: (value: W) => void): Option<W> {
    const found = super.nth(index, dropItem);
    if (found === null) this.emptied = true;
    return found;
  }

  override nthBack(index: number, dropItem?: (value: W) => void): Option<W> {
    const found = super.nthBack(index, dropItem);
    if (found === null) this.emptied = true;
    return found;
  }

  /** As Rust's writes it: what is left of the slice as `v`, the head or tail an exact one leaves
   * as `rem`, and the size. */
  debug(item: Debug<T>, formatter: Formatter): FmtResult {
    const total = length(this.source);
    const size = this.size;
    const first = this.offset + this.front;
    const past = this.offset + this.back;
    const given = first < past;
    const window = (start: number, end: number) => arrayOf(this.source).slice(start, end);
    const shown = DebugSlice(item);
    const struct = debugStruct(formatter, this.windowed);
    switch (this.windowed) {
      case "Chunks": {
        const left = given ? window(first * size, Math.min(past * size, total)) : [];
        return finishDebugStruct(fieldDebugStruct(fieldDebugStruct(struct, "v", left, shown), "chunk_size", size, DebugUsize));
      }
      case "ChunksExact": {
        const left = window(first * size, past * size);
        const rem = window(total - (total % size), total);
        const fields = fieldDebugStruct(fieldDebugStruct(struct, "v", left, shown), "rem", rem, shown);
        return finishDebugStruct(fieldDebugStruct(fields, "chunk_size", size, DebugUsize));
      }
      case "RChunks": {
        const left = given ? window(Math.max(total - past * size, 0), total - first * size) : [];
        return finishDebugStruct(fieldDebugStruct(fieldDebugStruct(struct, "v", left, shown), "chunk_size", size, DebugUsize));
      }
      case "RChunksExact": {
        const left = window(total - past * size, total - first * size);
        const rem = window(0, total % size);
        const fields = fieldDebugStruct(fieldDebugStruct(struct, "v", left, shown), "rem", rem, shown);
        return finishDebugStruct(fieldDebugStruct(fields, "chunk_size", size, DebugUsize));
      }
      case "Windows": {
        const left = this.emptied ? [] : window(first, Math.min(past + size - 1, total));
        return finishDebugStruct(fieldDebugStruct(fieldDebugStruct(struct, "v", left, shown), "size", size, DebugUsize));
      }
    }
  }
}

/** `Debug` of a slice's windows, as each of Rust's types of them writes itself. */
export function debugSliceWindows<T>(item: Debug<T>): Debug<object> {
  return {
    fmt: (windows, formatter) => {
      if (windows instanceof SliceWindows) return windows.debug(item, formatter);
      throw new Error("rydshift: the `Debug` of the windows of a slice that no slice made");
    },
  };
}

function nonZero(size: number, what: string, at: Location | undefined): undefined {
  if (size === 0) panic(`${what} size must be non-zero`, LITERAL, "report", at);
  return undefined;
}

/** The starts of the chunks of `total` elements, `size` apart; `exact` leaves a short last one. */
function chunkStarts(total: number, size: number, exact: boolean): number[] {
  const starts: number[] = [];
  for (let start = 0; exact ? start + size <= total : start < total; start += size) starts.push(start);
  return starts;
}

/** The windows of `size` elements counted from the end, last first; `exact` leaves the head. */
function backRuns<T>(values: Slice<T>, size: number, exact: boolean): SliceMut<T>[] {
  const runs: SliceMut<T>[] = [];
  let end = length(values);
  while (end >= size) {
    runs.push(sliceMut(values, end - size, end));
    end -= size;
  }
  if (!exact && end > 0) runs.push(sliceMut(values, 0, end));
  return runs;
}

/**
 * The windows of `size` elements that are views of the slice's, for a program that reads where
 * their elements lie: overlapping, or its chunks.
 */
function views<T>(values: Slice<T>, size: number, windowed: Copied): SliceMut<T>[] {
  const total = length(values);
  const starts = windowed === "Windows"
    ? Array.from({ length: Math.max(total - size + 1, 0) }, (_, start) => start)
    : chunkStarts(total, size, windowed === "ChunksExact");
  return starts.map((start) => sliceMut(values, start, Math.min(start + size, total)));
}

/** `windows` of a slice whose elements' addresses the program reads, each a view of the slice. */
export function windowsPlaced<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<Slice<T>> {
  nonZero(size, "window", at);
  return new SliceWindows<T, Slice<T>>(views(values, size, "Windows"), values, size, "Windows");
}

/** `chunks` of a slice whose elements' addresses the program reads, each a view of the slice. */
export function chunksPlaced<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<Slice<T>> {
  nonZero(size, "chunk", at);
  return new SliceWindows<T, Slice<T>>(views(values, size, "Chunks"), values, size, "Chunks");
}

/** The windows of `size` elements that are copies of the slice's: overlapping, or its chunks. */
type Copied = "Windows" | "Chunks" | "ChunksExact";

function copies<T>(values: Slice<T>, size: number, windowed: Copied): T[][] {
  const array = arrayOf(values);
  if (windowed !== "Windows") return chunkStarts(array.length, size, windowed === "ChunksExact").map((start) => array.slice(start, start + size));
  const result: T[][] = [];
  for (let index = 0; index + size <= array.length; index += 1) result.push(array.slice(index, index + size));
  return result;
}

/** The windows `windowed` cuts `values` into, which a worker's message makes again as they were cut. */
export function windowsOf<T>(values: Slice<T>, size: number, windowed: Windowed): SliceWindows<T, Slice<T>> {
  const cut: Slice<T>[] = windowed === "RChunks" || windowed === "RChunksExact"
    ? backRuns(values, size, windowed === "RChunksExact")
    : copies(values, size, windowed);
  return new SliceWindows<T, Slice<T>>(cut, values, size, windowed);
}

export function windows<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<T[]> {
  nonZero(size, "window", at);
  return new SliceWindows(copies(values, size, "Windows"), values, size, "Windows");
}

export function chunks<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<T[]> {
  nonZero(size, "chunk", at);
  return new SliceWindows(copies(values, size, "Chunks"), values, size, "Chunks");
}

export function chunksExact<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<Slice<T>> {
  nonZero(size, "chunk", at);
  return new SliceWindows<T, Slice<T>>(copies(values, size, "ChunksExact"), values, size, "ChunksExact");
}

/** `rchunks`: runs of `size` from the end, the last given the short head. */
export function rchunks<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<Slice<T>> {
  nonZero(size, "chunk", at);
  return new SliceWindows<T, Slice<T>>(backRuns(values, size, false), values, size, "RChunks");
}

/** `rchunks_exact`: runs of exactly `size` from the end, leaving the short head. */
export function rchunksExact<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<Slice<T>> {
  nonZero(size, "chunk", at);
  return new SliceWindows<T, Slice<T>>(backRuns(values, size, true), values, size, "RChunksExact");
}

/**
 * The runs of a slice lent mutably: the slice, the size of a run, which of Rust's types it is and
 * what exact runs leave over of the slice, which `into_remainder` lends.
 */
export class MutWindows<T> extends ArrayIter<Slice<T>> {
  /** Whether an `nth` past the end left it an empty slice of nothing, as Rust's does. */
  emptied = false;

  constructor(
    runs: readonly Slice<T>[],
    readonly source: Slice<T>,
    readonly size: number,
    readonly windowed: "ChunksMut" | "ChunksExactMut" | "RChunksMut" | "RChunksExactMut",
    readonly remainder: Slice<T>,
  ) {
    super(runs);
  }

  override nth(index: number, dropItem?: (value: Slice<T>) => void): Option<Slice<T>> {
    const found = super.nth(index, dropItem);
    if (found === null) this.emptied = true;
    return found;
  }

  override nthBack(index: number, dropItem?: (value: Slice<T>) => void): Option<Slice<T>> {
    const found = super.nthBack(index, dropItem);
    if (found === null) this.emptied = true;
    return found;
  }

  /** What is left of the slice: where it begins and how many elements it has. */
  private left(): readonly [number, number] {
    const total = length(this.source);
    const backward = this.windowed === "RChunksMut" || this.windowed === "RChunksExactMut";
    const given = Math.min(this.front * this.size, total);
    const past = Math.min(this.back * this.size, total);
    return backward ? [total - past, past - given] : [given, past - given];
  }

  /** As Rust's writes it: the pointer to what is left as `v`, what is left over, and the size. */
  debug(item: Debug<T>, layout: SortLayout, formatter: Formatter): FmtResult {
    const [start, left] = this.left();
    const address = this.emptied ? BigInt(layout.align) : sliceAddress(this.source, layout) + BigInt(start) * BigInt(layout.size);
    const pointed: Debug<bigint> = { fmt: (at, inner) => lengthPointer(inner, at, this.emptied ? 0n : BigInt(left)) };
    let struct = fieldDebugStruct(debugStruct(formatter, this.windowed), "v", address, pointed);
    if (this.windowed === "ChunksExactMut" || this.windowed === "RChunksExactMut") struct = fieldDebugStruct(struct, "rem", arrayOf(this.remainder), DebugSlice(item));
    struct = fieldDebugStruct(struct, "chunk_size", this.size, DebugUsize);
    if (this.windowed === "RChunksExactMut") return finishDebugStruct(struct);
    const marker: Debug<string> = { fmt: (name, inner) => writeStrFormatter(inner, `PhantomData<&mut ${name}>`) };
    return finishDebugStruct(fieldDebugStruct(struct, "_marker", layout.name, marker));
  }
}

/** `Debug` of a slice's mutable runs, of elements laid out as `layout`. */
export function debugMutWindows<T>(item: Debug<T>, layout: SortLayout): Debug<object> {
  return {
    fmt: (windows, formatter) => {
      if (windows instanceof MutWindows) return windows.debug(item, layout, formatter);
      throw new Error("rydshift: the `Debug` of the mutable runs of a slice that no slice made");
    },
  };
}

/** `chunks_mut`: windows of `size` elements that each change the slice in place, the last
 * shorter where the length is not a multiple. */
export function chunksMut<T>(values: T[] | SliceMut<T>, size: number, at?: Location): ArrayIter<T[] | SliceMut<T>> {
  nonZero(size, "chunk", at);
  const total = length(values);
  const runs = chunkStarts(total, size, false).map((start) => sliceMut(values, start, Math.min(start + size, total)));
  return new MutWindows<T>(runs, values, size, "ChunksMut", sliceMut(values, total, total));
}

/** `chunks_exact_mut`: windows of exactly `size` elements that change the slice in place. */
export function chunksExactMut<T>(values: T[] | SliceMut<T>, size: number, at?: Location): ArrayIter<T[] | SliceMut<T>> {
  nonZero(size, "chunk", at);
  const total = length(values);
  const runs = chunkStarts(total, size, true).map((start) => sliceMut(values, start, start + size));
  return new MutWindows<T>(runs, values, size, "ChunksExactMut", sliceMut(values, total - (total % size), total));
}

/** `ChunksExact::remainder` and `RChunksExact::remainder`: what is left over of the slice, at its end or its start. */
export function chunksRemainder<T>(chunks: ArrayIter<Slice<T>>): Slice<T> {
  if (!(chunks instanceof SliceWindows)) return panic("rydshift: the remainder of what no exact chunks of a slice made");
  const total = length(chunks.source);
  const left = total % chunks.size;
  return chunks.windowed === "RChunksExact" ? sliceMut(chunks.source, 0, left) : sliceMut(chunks.source, total - left, total);
}

/** `ChunksExactMut::into_remainder` and `RChunksExactMut::into_remainder`: what is left over, lent mutably. */
export function chunksIntoRemainder<T>(chunks: ArrayIter<T[] | SliceMut<T>>): T[] | SliceMut<T> {
  return chunks instanceof MutWindows ? chunks.remainder : panic("rydshift: the remainder of what no exact chunks of a slice made");
}

export function rchunksMut<T>(values: T[] | SliceMut<T>, size: number, at?: Location): ArrayIter<T[] | SliceMut<T>> {
  nonZero(size, "chunk", at);
  return new MutWindows<T>(backRuns(values, size, false), values, size, "RChunksMut", sliceMut(values, 0, 0));
}

export function rchunksExactMut<T>(values: T[] | SliceMut<T>, size: number, at?: Location): ArrayIter<T[] | SliceMut<T>> {
  nonZero(size, "chunk", at);
  return new MutWindows<T>(backRuns(values, size, true), values, size, "RChunksExactMut", sliceMut(values, 0, length(values) % size));
}
